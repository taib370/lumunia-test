#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod modpack;
mod skin;
mod workspace;

use eframe::egui::{self, vec2, Align, Color32, RichText, Rounding, Sense, Stroke};

pub const BG: Color32 = Color32::from_rgb(13, 11, 20);
pub const SURFACE: Color32 = Color32::from_rgb(22, 18, 36);
pub const RAISED: Color32 = Color32::from_rgb(31, 24, 51);
pub const LINE: Color32 = Color32::from_rgb(46, 35, 80);
pub const TEXT: Color32 = Color32::from_rgb(245, 243, 255);
pub const MUTED: Color32 = Color32::from_rgb(167, 155, 199);
pub const VIOLET: Color32 = Color32::from_rgb(168, 85, 247);
pub const DEEP: Color32 = Color32::from_rgb(109, 40, 217);
pub const SOFT: Color32 = Color32::from_rgb(192, 132, 252);

#[derive(Default, PartialEq, Clone, Copy)]
enum Tab {
    #[default]
    Home,
    Skin,
    Pack,
    Workspace,
}

#[derive(Default)]
struct Lumunia {
    tab: Tab,
    skin: skin::Skin,
    pack: modpack::Modpack,
    workspace: workspace::Workspace,
}

fn main() -> Result<(), eframe::Error> {
    // the Lumunia icon (window + taskbar)
    let icon = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .expect("icon")
        .to_rgba8();
    let (width, height) = icon.dimensions();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Lumunia")
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(egui::IconData { rgba: icon.into_raw(), width, height }),
        ..Default::default()
    };
    eframe::run_native(
        "Lumunia",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(Lumunia::default()))
        }),
    )
}

fn apply_theme(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = RAISED;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = DEEP;
    v.hyperlink_color = SOFT;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.inactive.bg_fill = RAISED;
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_fill = LINE;
    v.widgets.hovered.weak_bg_fill = LINE;
    v.widgets.active.bg_fill = DEEP;
    v.widgets.active.weak_bg_fill = DEEP;
    let round = Rounding::same(10.0);
    v.widgets.noninteractive.rounding = round;
    v.widgets.inactive.rounding = round;
    v.widgets.hovered.rounding = round;
    v.widgets.active.rounding = round;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(10.0, 10.0);
        s.spacing.button_padding = vec2(14.0, 8.0);
    });
}

/// The Lumunia cube, drawn with code (no image file needed)
fn paint_logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let s = size / 64.0;
    let pt = |x: f32, y: f32| rect.min + vec2(x * s, y * s);
    let faces = [
        (vec![pt(32.0, 4.0), pt(56.2, 18.0), pt(32.0, 32.0), pt(7.8, 18.0)], SOFT),
        (vec![pt(7.8, 18.0), pt(32.0, 32.0), pt(32.0, 60.0), pt(7.8, 46.0)], Color32::from_rgb(124, 58, 237)),
        (vec![pt(32.0, 32.0), pt(56.2, 18.0), pt(56.2, 46.0), pt(32.0, 60.0)], Color32::from_rgb(91, 33, 182)),
    ];
    for (points, color) in faces {
        ui.painter().add(egui::Shape::convex_polygon(points, color, Stroke::new(1.0, BG)));
    }
}

fn nav(ui: &mut egui::Ui, text: &str, selected: bool) -> bool {
    let w = ui.available_width();
    let fill = if selected { DEEP } else { Color32::TRANSPARENT };
    let button = egui::Button::new(RichText::new(text).size(15.0))
        .fill(fill)
        .min_size(vec2(w, 38.0));
    ui.add(button).clicked()
}

fn card(ui: &mut egui::Ui, title: &str, text: &str, soon: bool) -> bool {
    let out = egui::Frame::none()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, LINE))
        .rounding(Rounding::same(16.0))
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_width(300.0);
            ui.set_min_height(96.0);
            ui.label(RichText::new(title).size(19.0).strong());
            ui.label(RichText::new(text).color(MUTED));
            if soon {
                ui.label(RichText::new("  Coming soon  ").small().color(SOFT).background_color(RAISED));
            }
        });
    if soon {
        return false;
    }
    let resp = out.response.interact(Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter().rect_stroke(out.response.rect, Rounding::same(16.0), Stroke::new(1.5, VIOLET));
    }
    resp.clicked()
}

fn home(ui: &mut egui::Ui, tab: &mut Tab) {
    ui.label(RichText::new("Welcome to Lumunia").size(30.0).strong());
    ui.label(RichText::new("Your local studio for Minecraft skins and modpacks. Everything stays on your computer.").color(MUTED));
    ui.add_space(14.0);
    ui.horizontal_wrapped(|ui| {
        if card(ui, "Skin Studio", "Draw your own skin pixel by pixel and export it as a PNG.", false) {
            *tab = Tab::Skin;
        }
        if card(ui, "Modpack Builder", "Pick your mods, choose a loader and export a .mrpack file.", false) {
            *tab = Tab::Pack;
        }
        if card(ui, "Local Workspace", "Create a local modding folder and organize your mods and game assets.", false) {
            *tab = Tab::Workspace;
        }
    });
    ui.add_space(18.0);
    ui.add_space(8.0);
    ui.label(RichText::new("Coming soon").size(20.0).strong());
    ui.horizontal_wrapped(|ui| {
        card(ui, "Linux version", "Lumunia for Linux is on the way.", true);
        card(ui, "Pentad user", "Special features for Pentad users.", true);
    });
}

impl eframe::App for Lumunia {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("nav")
            .exact_width(230.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(SURFACE).stroke(Stroke::new(1.0, LINE)).inner_margin(18.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    paint_logo(ui, 34.0);
                    ui.label(RichText::new("Lumunia").size(22.0).strong());
                });
                ui.add_space(18.0);
                if nav(ui, "Home", self.tab == Tab::Home) {
                    self.tab = Tab::Home;
                }
                if nav(ui, "Skin Studio", self.tab == Tab::Skin) {
                    self.tab = Tab::Skin;
                }
                if nav(ui, "Modpack Builder", self.tab == Tab::Pack) {
                    self.tab = Tab::Pack;
                }
                ui.with_layout(egui::Layout::bottom_up(Align::Min), |ui| {
                    ui.label(RichText::new(format!("v{}  for Windows", env!("CARGO_PKG_VERSION"))).small().color(MUTED));
                    let w = ui.available_width();
                    ui.add_enabled(false, egui::Button::new("For Pentad user (soon)").min_size(vec2(w, 38.0)));
                    ui.add_enabled(false, egui::Button::new("Linux version (soon)").min_size(vec2(w, 38.0)));
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(28.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let tab = self.tab;
                    match tab {
                        Tab::Home => home(ui, &mut self.tab),
                        Tab::Skin => self.skin.ui(ui),
                        Tab::Pack => self.pack.ui(ui),
                        Tab::Workspace => self.workspace.ui(ui),
                    }
                });
            });
    }
}
