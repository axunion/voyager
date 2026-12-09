use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui;

use crate::core::fs::{Entry, list_roots, read_directory};

const ROW_HEIGHT: f32 = 28.0;

type LoadResult = (u64, PathBuf, Result<Vec<Entry>, String>);

pub struct App {
    path: PathBuf,
    path_input: String,
    filter: String,
    entries: Vec<Entry>,
    /// Indices into `entries` that match `filter`, rebuilt only when either changes.
    visible: Vec<usize>,
    roots: Vec<Entry>,
    error: Option<String>,
    dropped: Vec<String>,
    /// Set when a new directory is shown, so its list starts at the top.
    scroll_to_top: bool,
    /// Only the newest load may commit; older results are dropped on arrival.
    load_seq: u64,
    load_tx: Sender<LoadResult>,
    load_rx: Receiver<LoadResult>,
    roots_rx: Receiver<Vec<Entry>>,
}

impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        let (load_tx, load_rx) = channel();
        // Probing drive letters can block for seconds on a disconnected
        // network drive, so it must not hold up the first frame.
        let (roots_tx, roots_rx) = channel();
        let roots_ctx = ctx.clone();
        std::thread::spawn(move || {
            if roots_tx.send(list_roots()).is_ok() {
                roots_ctx.request_repaint();
            }
        });
        let mut app = Self {
            path: PathBuf::new(),
            path_input: String::new(),
            filter: String::new(),
            entries: Vec::new(),
            visible: Vec::new(),
            roots: Vec::new(),
            error: None,
            dropped: Vec::new(),
            scroll_to_top: false,
            load_seq: 0,
            load_tx,
            load_rx,
            roots_rx,
        };
        app.navigate(ctx, std::env::home_dir().unwrap_or_else(|| "/".into()));
        app
    }

    /// Reads `path` off the UI thread; the list and path change only when the
    /// read succeeds, so a failed navigation leaves the user where they were.
    fn navigate(&mut self, ctx: &egui::Context, path: PathBuf) {
        self.load_seq += 1;
        let seq = self.load_seq;
        let tx = self.load_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = read_directory(&path, true);
            if tx.send((seq, path, result)).is_ok() {
                ctx.request_repaint();
            }
        });
    }

    fn receive_loads(&mut self) {
        if let Ok(roots) = self.roots_rx.try_recv() {
            self.roots = roots;
        }
        while let Ok((seq, path, result)) = self.load_rx.try_recv() {
            if seq != self.load_seq {
                continue;
            }
            match result {
                Ok(entries) => {
                    self.entries = entries;
                    self.path_input = path.to_string_lossy().into_owned();
                    self.path = path;
                    self.filter.clear();
                    self.refilter();
                    self.scroll_to_top = true;
                    self.error = None;
                }
                Err(e) => self.error = Some(e),
            }
        }
    }

    fn refilter(&mut self) {
        let needle = self.filter.to_lowercase();
        self.visible = (0..self.entries.len())
            .filter(|&i| self.entries[i].name.to_lowercase().contains(&needle))
            .collect();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.receive_loads();
        let ctx = ui.ctx().clone();
        let mut target: Option<PathBuf> = None;
        let mut filter_changed = false;

        let dropped: Vec<String> = ui.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_string_lossy().into_owned())
                .collect()
        });
        if !dropped.is_empty() {
            self.dropped = dropped;
        }

        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("⬆").clicked()
                    && let Some(parent) = self.path.parent()
                {
                    target = Some(parent.to_path_buf());
                }
                let path_edit = ui.add(
                    egui::TextEdit::singleline(&mut self.path_input)
                        .desired_width(ui.available_width() - 220.0),
                );
                if path_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    target = Some(PathBuf::from(&self.path_input));
                }
                filter_changed = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.filter)
                            .hint_text("Filter")
                            .desired_width(f32::INFINITY),
                    )
                    .changed();
            });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        });

        if filter_changed {
            self.refilter();
        }

        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{} items", self.entries.len()));
                ui.separator();
                ui.label(format!("frames: {}", ui.ctx().cumulative_frame_nr()));
                if !self.dropped.is_empty() {
                    ui.separator();
                    ui.label(format!("dropped: {}", self.dropped.join(", ")));
                }
            });
        });

        egui::Panel::left("roots").show(ui, |ui| {
            for root in &self.roots {
                if ui.button(&root.name).clicked() {
                    target = Some(root.path.clone());
                }
            }
        });

        let scroll_to_top = std::mem::take(&mut self.scroll_to_top);
        egui::CentralPanel::default().show(ui, |ui| {
            let mut scroll_area = egui::ScrollArea::vertical().auto_shrink(false);
            if scroll_to_top {
                scroll_area = scroll_area.vertical_scroll_offset(0.0);
            }
            scroll_area.show_rows(ui, ROW_HEIGHT, self.visible.len(), |ui, rows| {
                for &index in &self.visible[rows] {
                    let entry = &self.entries[index];
                    let icon = match (entry.is_dir, entry.is_symlink) {
                        (_, true) => "🔗",
                        (true, false) => "📁",
                        (false, false) => "📄",
                    };
                    let size = entry.size.map(|s| format!("{s} B")).unwrap_or_default();
                    let row = ui
                        .horizontal(|ui| {
                            let row = ui.add_sized(
                                [ui.available_width() - 140.0, ROW_HEIGHT],
                                egui::Button::selectable(false, format!("{icon} {}", entry.name)),
                            );
                            ui.label(size);
                            row
                        })
                        .inner;
                    if row.double_clicked() && entry.is_dir {
                        target = Some(entry.path.clone());
                    }
                }
            });
        });

        if let Some(path) = target {
            self.navigate(&ctx, path);
        }
    }
}
