use std::process::Command;
use std::str;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use crossbeam_channel as chan;
use eframe::egui;

fn map_wsl_to_windows(p: &str) -> Option<String> {
    if let Some(rest) = p.strip_prefix("/mnt/") {
        let mut it = rest.splitn(2, '/');
        if let Some(drive) = it.next() {
            if drive.len() == 1 {
                if let Some(tail) = it.next() {
                    let d = drive.chars().next().unwrap().to_ascii_uppercase();
                    let tail = tail.replace('/', "\\");
                    return Some(format!("{}:\\{}", d, tail));
                }
            }
        }
    }
    None
}

fn run_plocate(query: &str, basename_only: bool, limit: usize, case_insensitive: bool) -> Result<Vec<String>> {
    if query.trim().is_empty() {
        return Ok(Vec::new());
    }
    // Build args
    let mut args = vec!["plocate", "-0", "--literal", "-l", &limit.to_string()];
    if basename_only {
        args.push("-b");
    } else {
        args.push("-w");
    }
    if case_insensitive {
        args.push("-i");
    }
    args.push(query);

    let out = Command::new("wsl.exe")
        .args(&args)
        .output()
        .with_context(|| "Failed to spawn wsl.exe; ensure WSL is installed")?;

    if !out.status.success() {
        // plocate returns non-zero on no matches; treat as empty.
        // Other errors will often print to stderr.
    }

    let bytes = out.stdout;
    let mut res = Vec::new();
    let mut start = 0usize;
    for (i, b) in bytes.iter().enumerate() {
        if *b == 0 {
            if i > start {
                if let Ok(s) = str::from_utf8(&bytes[start..i]) {
                    res.push(s.to_string());
                }
            }
            start = i + 1;
        }
    }
    Ok(res)
}

struct App {
    query: String,
    results: Vec<String>,
    mapped: Vec<String>,
    basename_only: bool,
    case_insensitive: bool,
    limit: usize,
    status: String,
    last_edit: Option<Instant>,
    searching: bool,
    sel: Option<usize>,
    tx: chan::Sender<String>,
    rx: chan::Receiver<(String, Result<Vec<String>>)> ,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, tx: chan::Sender<String>, rx: chan::Receiver<(String, Result<Vec<String>>)> ) -> Self {
        cc.egui_ctx.set_pixels_per_point(1.1);
        Self {
            query: String::new(),
            results: Vec::new(),
            mapped: Vec::new(),
            basename_only: true,
            case_insensitive: true,
            limit: 500,
            status: "Ready".into(),
            last_edit: None,
            searching: false,
            sel: None,
            tx,
            rx,
        }
    }

    fn trigger_search(&mut self) {
        if !self.searching {
            let _ = self.tx.send(self.query.clone());
            self.searching = true;
            self.status = "Searching…".into();
        }
    }

    fn open_selected(&self, folder_only: bool) {
        if let Some(i) = self.sel {
            if let Some(p) = self.mapped.get(i) {
                if folder_only {
                    // explorer.exe /select,"path"
                    let _ = Command::new("explorer.exe").args(["/select,", p]).spawn();
                } else {
                    let _ = open::that(p);
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Receive latest search completion (only keep last to avoid flicker)
        while let Ok((q, r)) = self.rx.try_recv() {
            if q == self.query {
                self.searching = false;
                match r {
                    Ok(paths) => {
                        self.results = paths;
                        self.mapped = self
                            .results
                            .iter()
                            .map(|s| map_wsl_to_windows(s).unwrap_or_else(|| s.clone()))
                            .collect();
                        self.status = format!("{} results", self.mapped.len());
                        if self.sel.map(|i| i >= self.mapped.len()).unwrap_or(true) {
                            self.sel = if self.mapped.is_empty() { None } else { Some(0) };
                        }
                    }
                    Err(e) => {
                        self.results.clear();
                        self.mapped.clear();
                        self.status = format!("Error: {}", e);
                    }
                }
            }
        }

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let resp = ui.add_sized(
                    ui.available_size() * egui::vec2(0.7, 0.0),
                    egui::TextEdit::singleline(&mut self.query).hint_text("Type to search…"),
                );
                if resp.changed() {
                    self.last_edit = Some(Instant::now());
                }
                if ui.button("Open").clicked() {
                    self.open_selected(false);
                }
                if ui.button("Show in folder").clicked() {
                    self.open_selected(true);
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.basename_only, "Name only");
                ui.checkbox(&mut self.case_insensitive, "Case-insensitive");
                ui.label("Limit:");
                ui.add(egui::DragValue::new(&mut self.limit).clamp_range(10..=50_000));
                ui.label(&self.status);
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let height = ui.available_height();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(
                ui,
                ui.text_style_height(&egui::TextStyle::Body),
                self.mapped.len(),
                |ui, range| {
                    for i in range {
                        let selected = self.sel == Some(i);
                        let label = if let Some(orig) = self.results.get(i) {
                            format!("{}\n{}", self.mapped[i], orig)
                        } else {
                            self.mapped[i].clone()
                        };
                        let resp = ui.selectable_label(selected, label);
                        if resp.clicked() { self.sel = Some(i); }
                        if resp.double_clicked() { self.sel = Some(i); self.open_selected(false); }
                    }
                },
            );
        });

        // Keyboard shortcuts
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.open_selected(false);
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter)) {
            self.open_selected(true);
        }

        // Debounce search (200 ms after last edit)
        if let Some(t) = self.last_edit {
            if t.elapsed() >= Duration::from_millis(200) {
                self.last_edit = None;
                self.trigger_search();
            }
        }

        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

fn main() -> Result<()> {
    // Background worker thread for searches.
    let (tx_req, rx_req) = chan::unbounded::<String>();
    let (tx_res, rx_res) = chan::unbounded::<(String, Result<Vec<String>>)>( );

    std::thread::spawn(move || {
        // Last query executed; collapse bursts
        let mut last_q = String::new();
        loop {
            match rx_req.recv() {
                Ok(q) => {
                    last_q = q;
                    // Drain any queued queries to keep only the latest
                    while let Ok(q2) = rx_req.try_recv() { last_q = q2; }
                    let res = run_plocate(&last_q, true, 500, true);
                    let _ = tx_res.send((last_q.clone(), res));
                }
                Err(_) => break,
            }
        }
    });

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "BlazeSearch",
        native_options,
        Box::new(|cc| Box::new(App::new(cc, tx_req, rx_res))),
    )?;
    Ok(())
}
