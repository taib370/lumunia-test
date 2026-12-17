use crate::{DEEP, MUTED, SOFT};
use eframe::egui::{self, Color32, RichText};
use std::{io::Write, path::PathBuf};

// name shown, name used inside the .mrpack file
const LOADERS: [(&str, &str); 4] = [
    ("Fabric", "fabric-loader"),
    ("Quilt", "quilt-loader"),
    ("Forge", "forge"),
    ("NeoForge", "neoforge"),
];

pub struct Modpack {
    name: String,
    version: String,
    mc: String,
    loader: usize,
    loader_ver: String,
    mods: Vec<PathBuf>,
    msg: String,
    ok: bool,
}

impl Default for Modpack {
    fn default() -> Self {
        Self {
            name: "My modpack".to_string(),
            version: "1.0.0".to_string(),
            mc: "1.21.1".to_string(),
            loader: 0,
            loader_ver: String::new(),
            mods: Vec::new(),
            msg: String::new(),
            ok: false,
        }
    }
}

impl Modpack {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Modpack Builder").size(30.0).strong());
        ui.label(RichText::new("Build a modpack from your own mod files and export it as a .mrpack.").color(MUTED));
        ui.add_space(8.0);

        egui::Grid::new("pack_fields").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
            ui.label("Pack name");
            ui.text_edit_singleline(&mut self.name);
            ui.end_row();
            ui.label("Pack version");
            ui.text_edit_singleline(&mut self.version);
            ui.end_row();
            ui.label("Minecraft version");
            ui.text_edit_singleline(&mut self.mc);
            ui.end_row();
            ui.label("Mod loader");
            egui::ComboBox::from_id_source("loader")
                .selected_text(LOADERS[self.loader].0)
                .show_ui(ui, |ui| {
                    for (i, (shown, _)) in LOADERS.iter().enumerate() {
                        ui.selectable_value(&mut self.loader, i, *shown);
                    }
                });
            ui.end_row();
            ui.label("Loader version");
            ui.text_edit_singleline(&mut self.loader_ver).on_hover_text("For example 0.16.10 for Fabric");
            ui.end_row();
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Mods ({})", self.mods.len())).size(20.0).strong());
            if ui.button("Add .jar files").clicked() {
                if let Some(files) = rfd::FileDialog::new().add_filter("Minecraft mod", &["jar"]).pick_files() {
                    for f in files {
                        if !self.mods.contains(&f) {
                            self.mods.push(f);
                        }
                    }
                }
            }
        });

        let mut remove = None;
        egui::ScrollArea::vertical().max_height(230.0).id_source("mods").show(ui, |ui| {
            for (i, path) in self.mods.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(path.file_name().and_then(|n| n.to_str()).unwrap_or("?"));
                    if ui.small_button("Remove").clicked() {
                        remove = Some(i);
                    }
                });
            }
        });
        if let Some(i) = remove {
            self.mods.remove(i);
        }

        ui.add_space(10.0);
        if ui.add(egui::Button::new(RichText::new("Export .mrpack").strong()).fill(DEEP)).clicked() {
            match self.export() {
                Ok(path) => {
                    self.ok = true;
                    self.msg = format!("Saved {}", path.display());
                }
                Err(e) => {
                    self.ok = false;
                    self.msg = e;
                }
            }
        }
        if !self.msg.is_empty() {
            let color = if self.ok { SOFT } else { Color32::from_rgb(248, 113, 113) };
            ui.label(RichText::new(&self.msg).color(color));
        }
    }

    fn export(&mut self) -> Result<PathBuf, String> {
        if self.name.trim().is_empty() || self.version.trim().is_empty() || self.mc.trim().is_empty() {
            return Err("Fill in the pack name, version and Minecraft version.".to_string());
        }
        if self.loader_ver.trim().is_empty() {
            return Err("Fill in the loader version.".to_string());
        }
        let path = rfd::FileDialog::new()
            .set_file_name(format!("{}.mrpack", self.name.trim()))
            .add_filter("Modrinth modpack", &["mrpack"])
            .save_file()
            .ok_or_else(String::new)?; // empty message = the user cancelled

        let mut deps = serde_json::Map::new();
        deps.insert("minecraft".to_string(), self.mc.trim().into());
        deps.insert(LOADERS[self.loader].1.to_string(), self.loader_ver.trim().into());
        let index = serde_json::json!({
            "formatVersion": 1,
            "game": "minecraft",
            "versionId": self.version.trim(),
            "name": self.name.trim(),
            "summary": "Made with Lumunia",
            "files": [],
            "dependencies": deps
        });

        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::FileOptions::default();
        zip.start_file("modrinth.index.json", options).map_err(|e| e.to_string())?;
        zip.write_all(serde_json::to_string_pretty(&index).unwrap().as_bytes()).map_err(|e| e.to_string())?;
        for m in &self.mods {
            let name = m.file_name().and_then(|n| n.to_str()).ok_or("Bad mod file name")?;
            let bytes = std::fs::read(m).map_err(|e| format!("{name}: {e}"))?;
            zip.start_file(format!("overrides/mods/{name}"), options).map_err(|e| e.to_string())?;
            zip.write_all(&bytes).map_err(|e| e.to_string())?;
        }
        zip.finish().map_err(|e| e.to_string())?;
        Ok(path)
    }
}
