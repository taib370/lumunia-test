use crate::{MUTED, SOFT};
use eframe::egui::{self, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Vec2};

const N: usize = 64; // a Minecraft skin is 64x64 pixels
const CELL: f32 = 8.0; // size of one pixel on the screen

// name, x, y, width, height of each body part on the skin sheet
const GUIDE: [(&str, usize, usize, usize, usize); 8] = [
    ("Head", 0, 0, 32, 16),
    ("Hat", 32, 0, 32, 16),
    ("Right leg", 0, 16, 16, 16),
    ("Body", 16, 16, 24, 16),
    ("Right arm", 40, 16, 16, 16),
    ("Jacket", 16, 32, 24, 16),
    ("Left leg", 16, 48, 16, 16),
    ("Left arm", 32, 48, 16, 16),
];

pub struct Skin {
    px: Vec<Color32>,
    color: Color32,
    erase: bool,
    guide: bool,
    msg: String,
}

impl Default for Skin {
    fn default() -> Self {
        Self {
            px: vec![Color32::TRANSPARENT; N * N],
            color: Color32::from_rgb(168, 85, 247),
            erase: false,
            guide: true,
            msg: String::new(),
        }
    }
}

impl Skin {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Skin Studio").size(30.0).strong());
        ui.label(RichText::new("Draw on the 64x64 skin sheet, then export it as a PNG for Minecraft.").color(MUTED));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.color_edit_button_srgba(&mut self.color);
            ui.selectable_value(&mut self.erase, false, "Pencil");
            ui.selectable_value(&mut self.erase, true, "Eraser");
            ui.checkbox(&mut self.guide, "Layout guide");
            if ui.button("Clear").clicked() {
                self.px.fill(Color32::TRANSPARENT);
            }
            if ui.button("Open skin").clicked() {
                self.open();
            }
            if ui.button("Export PNG").clicked() {
                self.export();
            }
        });
        if !self.msg.is_empty() {
            ui.label(RichText::new(&self.msg).color(SOFT));
        }

        let (resp, painter) = ui.allocate_painter(Vec2::splat(CELL * N as f32), Sense::click_and_drag());
        let origin = resp.rect.min;
        for y in 0..N {
            for x in 0..N {
                let r = Rect::from_min_size(origin + vec2(x as f32 * CELL, y as f32 * CELL), Vec2::splat(CELL));
                let checker = if (x + y) % 2 == 0 { Color32::from_gray(44) } else { Color32::from_gray(54) };
                painter.rect_filled(r, 0.0, checker);
                let c = self.px[y * N + x];
                if c.a() > 0 {
                    painter.rect_filled(r, 0.0, c);
                }
            }
        }
        if self.guide {
            let col = Color32::from_rgba_unmultiplied(192, 132, 252, 170);
            for (name, x, y, w, h) in GUIDE {
                let r = Rect::from_min_size(
                    origin + vec2(x as f32 * CELL, y as f32 * CELL),
                    vec2(w as f32 * CELL, h as f32 * CELL),
                );
                painter.rect_stroke(r, 0.0, Stroke::new(1.5, col));
                painter.text(r.min + vec2(5.0, 3.0), Align2::LEFT_TOP, name, FontId::proportional(12.0), col);
            }
        }

        // draw while the mouse button is down
        if resp.is_pointer_button_down_on() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let p = (pos - origin) / CELL;
                let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
                if (0..N as i32).contains(&x) && (0..N as i32).contains(&y) {
                    self.px[y as usize * N + x as usize] = if self.erase { Color32::TRANSPARENT } else { self.color };
                }
            }
        }
    }

    fn open(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("PNG image", &["png"]).pick_file() else {
            return;
        };
        match image::open(&path) {
            Ok(img) => {
                let img = img.to_rgba8();
                if img.width() as usize != N || img.height() as usize != N {
                    self.msg = "This skin must be 64x64 pixels.".to_string();
                    return;
                }
                for (i, p) in img.pixels().enumerate() {
                    self.px[i] = Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]);
                }
                self.msg = format!("Opened {}", path.display());
            }
            Err(e) => self.msg = format!("Could not open the file: {e}"),
        }
    }

    fn export(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("skin.png")
            .add_filter("PNG image", &["png"])
            .save_file()
        else {
            return;
        };
        let mut rgba = Vec::with_capacity(N * N * 4);
        for c in &self.px {
            rgba.extend_from_slice(&c.to_srgba_unmultiplied());
        }
        let img = image::RgbaImage::from_raw(N as u32, N as u32, rgba).expect("size");
        self.msg = match img.save(&path) {
            Ok(_) => format!("Saved {}", path.display()),
            Err(e) => format!("Could not save: {e}"),
        };
    }
}
