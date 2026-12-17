use crate::{DEEP, MUTED, SOFT};
use eframe::egui::{self, Color32, RichText};
use std::{path::PathBuf, process::Command};

#[derive(Default)]
pub struct Workspace {
    root: Option<PathBuf>,
    message: String,
    success: bool,
}

impl Workspace {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Local Workspace").size(30.0).strong());
        ui.label(RichText::new("Prepare a clean, local Minecraft modding folder on your PC.").color(MUTED));
        ui.add_space(12.0);

        egui::Frame::none()
            .fill(crate::SURFACE)
            .stroke(egui::Stroke::new(1.0, crate::LINE))
            .rounding(egui::Rounding::same(14.0))
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.label(RichText::new("Workspace structure").size(19.0).strong());
                ui.label(RichText::new("Lumunia creates these folders inside the location you choose:").color(MUTED));
                ui.add_space(8.0);
                ui.monospace("Lumunia-Workspace/");
                ui.indent("workspace_tree", |ui| {
                    for folder in ["mods/", "config/", "resourcepacks/", "shaderpacks/", "saves/", "screenshots/"] {
                        ui.monospace(format!("├── {folder}"));
                    }
                });
                ui.add_space(12.0);
                if ui.add(egui::Button::new(RichText::new("Choose folder & create workspace").strong()).fill(DEEP)).clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_title("Choose a location for your Lumunia workspace").pick_folder() {
                        match Self::create_structure(&path) {
                            Ok(()) => {
                                self.root = Some(path);
                                self.success = true;
                                self.message = "Workspace created successfully.".into();
                            }
                            Err(e) => {
                                self.success = false;
                                self.message = format!("Could not create workspace: {e}");
                            }
                        }
                    }
                }
            });

        if let Some(root) = &self.root {
            ui.add_space(14.0);
            ui.label(RichText::new("Active workspace").size(19.0).strong());
            ui.label(root.display().to_string());
            ui.horizontal_wrapped(|ui| {
                if ui.button("Add .jar mods").clicked() {
                    if let Some(files) = rfd::FileDialog::new().add_filter("Minecraft mods", &["jar"]).pick_files() {
                        let mods_dir = root.join("mods");
                        let mut copied = 0usize;
                        let mut errors = Vec::new();
                        for file in files {
                            if let Some(name) = file.file_name() {
                                match std::fs::copy(&file, mods_dir.join(name)) {
                                    Ok(_) => copied += 1,
                                    Err(e) => errors.push(format!("{}: {e}", name.to_string_lossy())),
                                }
                            }
                        }
                        self.success = errors.is_empty();
                        self.message = if errors.is_empty() {
                            format!("Added {copied} mod file(s) to the workspace.")
                        } else {
                            format!("Copied {copied} file(s); {} error(s): {}", errors.len(), errors.join("; "))
                        };
                    }
                }
                if ui.button("Open workspace folder").clicked() {
                    match Self::open_folder(root) {
                        Ok(()) => {
                            self.success = true;
                            self.message = "Opened workspace folder.".into();
                        }
                        Err(e) => {
                            self.success = false;
                            self.message = format!("Could not open folder: {e}");
                        }
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Mods in workspace").strong());
            match std::fs::read_dir(root.join("mods")) {
                Ok(entries) => {
                    let mut names: Vec<String> = entries.flatten()
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect();
                    names.sort();
                    if names.is_empty() {
                        ui.label(RichText::new("No mods added yet.").color(MUTED));
                    } else {
                        for name in names {
                            ui.label(format!("• {name}"));
                        }
                    }
                }
                Err(e) => { ui.label(RichText::new(format!("Could not read mods folder: {e}")).color(MUTED)); }
            }
        } else {
            ui.add_space(10.0);
            ui.label(RichText::new("No workspace selected yet.").color(MUTED));
        }

        if !self.message.is_empty() {
            let color = if self.success { SOFT } else { Color32::from_rgb(248, 113, 113) };
            ui.add_space(8.0);
            ui.label(RichText::new(&self.message).color(color));
        }

        ui.add_space(16.0);
        ui.label(RichText::new("Note: this prepares local folders and copies your mod files. Installing Minecraft, resolving mod dependencies, and launching a game instance are planned for a later release.").small().color(MUTED));
    }

    fn create_structure(root: &PathBuf) -> std::io::Result<()> {
        for folder in ["mods", "config", "resourcepacks", "shaderpacks", "saves", "screenshots"] {
            std::fs::create_dir_all(root.join(folder))?;
        }
        Ok(())
    }

    fn open_folder(path: &PathBuf) -> std::io::Result<()> {
        #[cfg(target_os = "windows")]
        { Command::new("explorer").arg(path).spawn().map(|_| ()) }
        #[cfg(target_os = "linux")]
        { Command::new("xdg-open").arg(path).spawn().map(|_| ()) }
        #[cfg(target_os = "macos")]
        { Command::new("open").arg(path).spawn().map(|_| ()) }
    }
}
