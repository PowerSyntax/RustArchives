#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct FileEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
}

struct RustArchives {
    current_path: PathBuf,
    path_input: String,
    entries: Vec<FileEntry>,
    error_msg: Option<String>,
    show_hidden: bool,
}

impl RustArchives {
    fn new() -> Self {
        let initial_path = dirs::home_dir()
            .or_else(|| env::current_dir().ok())
            .unwrap_or_else(|| {
                if cfg!(target_os = "windows") {
                    PathBuf::from("C:\\")
                } else {
                    PathBuf::from("/")
                }
            });

        let mut app = Self {
            path_input: initial_path.to_string_lossy().to_string(),
            current_path: initial_path,
            entries: Vec::new(),
            error_msg: None,
            show_hidden: false,
        };
        app.refresh_entries();
        app
    }

    fn refresh_entries(&mut self) {
        self.entries.clear();
        self.error_msg = None;

        match fs::read_dir(&self.current_path) {
            Ok(read_dir) => {
                for entry in read_dir.flatten() {
                    let path = entry.path();
                    let name = entry.file_name().to_string_lossy().to_string();

                    if !self.show_hidden && name.starts_with('.') {
                        continue;
                    }

                    let metadata = entry.metadata().ok();
                    let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                    let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);

                    self.entries.push(FileEntry {
                        name,
                        path,
                        is_dir,
                        size,
                    });
                }

                self.entries.sort_by(|a, b| {
                    b.is_dir
                        .cmp(&a.is_dir)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                });
            }
            Err(e) => {
                self.error_msg = Some(format!("Error al leer el directorio: {}", e));
            }
        }
    }

    fn navigate_to(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.current_path = path;
            self.path_input = self.current_path.to_string_lossy().to_string();
            self.refresh_entries();
        }
    }

    fn open_file(path: &PathBuf) {
        #[cfg(target_os = "linux")]
        let _ = Command::new("xdg-open").arg(path).spawn();

        #[cfg(target_os = "windows")]
        let _ = Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn();
    }
}

impl eframe::App for RustArchives {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("🏠").on_hover_text("Inicio").clicked()
                    && let Some(home) = dirs::home_dir()
                {
                    self.navigate_to(home);
                }

                if ui.button("⬆").on_hover_text("Subir").clicked()
                    && let Some(parent) = self.current_path.parent()
                {
                    self.navigate_to(parent.to_path_buf());
                }

                if ui.button("🔄").on_hover_text("Recargar").clicked() {
                    self.refresh_entries();
                }

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.path_input)
                        .desired_width(ui.available_width() - 95.0),
                );

                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.navigate_to(PathBuf::from(&self.path_input));
                }

                if ui.checkbox(&mut self.show_hidden, "Ocultos").changed() {
                    self.refresh_entries();
                }
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(err) = &self.error_msg {
                ui.colored_label(egui::Color32::RED, err);
                return;
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut target_dir: Option<PathBuf> = None;

                for entry in &self.entries {
                    ui.horizontal(|ui| {
                        let label = if entry.is_dir {
                            format!("📁 {}", entry.name)
                        } else {
                            format!("📄 {}", entry.name)
                        };

                        if ui.selectable_label(false, label).double_clicked() {
                            if entry.is_dir {
                                target_dir = Some(entry.path.clone());
                            } else {
                                Self::open_file(&entry.path);
                            }
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !entry.is_dir {
                                ui.label(format!("{} B", entry.size));
                            }
                        });
                    });
                }

                if let Some(dir) = target_dir {
                    self.navigate_to(dir);
                }
            });
        });
    }
}

fn load_icon() -> egui::IconData {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes)
        .expect("No se pudo decodificar assets/icon.png")
        .into_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 550.0])
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "RustArchives",
        options,
        Box::new(|_cc| Ok(Box::new(RustArchives::new()))),
    )
}
