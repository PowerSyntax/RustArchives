#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use eframe::egui;

fn main() -> eframe::Result {
    let icon = load_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([600.0, 400.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "RustArchives",
        options,
        Box::new(|_cc| Ok(Box::new(RustArchivesApp::new()))),
    )
}

fn load_icon() -> egui::IconData {
    let bytes = include_bytes!("../assets/icon.png");
    let image = image::load_from_memory(bytes)
        .expect("No se pudo cargar assets/icon.png")
        .into_rgba8();
    let (width, height) = image.dimensions();

    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn initial_dir() -> PathBuf {
    if let Some(home) = dirs::home_dir()
        && home.is_dir()
    {
        return home;
    }

    if let Ok(current) = std::env::current_dir()
        && current.is_dir()
    {
        return current;
    }

    #[cfg(target_os = "windows")]
    {
        PathBuf::from(r"C:\")
    }

    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from("/")
    }
}

#[derive(Clone)]
struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: Option<u64>,
}

struct RustArchivesApp {
    current_dir: PathBuf,
    path_input: String,
    entries: Vec<Entry>,
    show_hidden: bool,
}

impl RustArchivesApp {
    fn new() -> Self {
        let current_dir = initial_dir();
        let path_input = current_dir.display().to_string();

        let mut app = Self {
            current_dir,
            path_input,
            entries: Vec::new(),
            show_hidden: false,
        };
        app.reload();
        app
    }

    fn navigate_to(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.current_dir = path;
            self.path_input = self.current_dir.display().to_string();
            self.reload();
        }
    }

    fn reload(&mut self) {
        self.entries.clear();

        let Ok(read_dir) = fs::read_dir(&self.current_dir) else {
            return;
        };

        for entry in read_dir.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();

            if !self.show_hidden && name.starts_with('.') {
                continue;
            }

            let Ok(metadata) = entry.metadata() else {
                continue;
            };

            let is_dir = metadata.is_dir();
            let size = if is_dir { None } else { Some(metadata.len()) };

            self.entries.push(Entry {
                name,
                path,
                is_dir,
                size,
            });
        }

        self.entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });
    }
}

impl eframe::App for RustArchivesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("🏠").on_hover_text("Inicio").clicked() {
                    self.navigate_to(initial_dir());
                }

                let parent = self.current_dir.parent().map(Path::to_path_buf);
                if ui
                    .add_enabled(parent.is_some(), egui::Button::new("⬆"))
                    .on_hover_text("Subir")
                    .clicked()
                    && let Some(parent) = parent
                {
                    self.navigate_to(parent);
                }

                if ui.button("🔄").on_hover_text("Recargar").clicked() {
                    self.reload();
                }

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.path_input)
                        .desired_width(f32::INFINITY),
                );

                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let path = PathBuf::from(self.path_input.trim());
                    if path.is_dir() {
                        self.navigate_to(path);
                    } else {
                        self.path_input = self.current_dir.display().to_string();
                    }
                }

                if ui.checkbox(&mut self.show_hidden, "Ocultos").changed() {
                    self.reload();
                }
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut open_dir: Option<PathBuf> = None;
                    let mut open_path: Option<PathBuf> = None;

                    for entry in &self.entries {
                        ui.horizontal(|ui| {
                            let icon = if entry.is_dir { "📁" } else { "📄" };
                            let label = format!("{icon} {}", entry.name);

                            let response = ui.selectable_label(false, label);

                            if response.double_clicked() {
                                if entry.is_dir {
                                    open_dir = Some(entry.path.clone());
                                } else {
                                    open_path = Some(entry.path.clone());
                                }
                            }

                            if let Some(size) = entry.size {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(format!("{size} B"));
                                    },
                                );
                            }
                        });
                    }

                    if let Some(path) = open_dir {
                        self.navigate_to(path);
                    } else if let Some(path) = open_path {
                        open_file(&path);
                    }
                });
        });
    }
}

fn open_file(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .spawn();
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
}
