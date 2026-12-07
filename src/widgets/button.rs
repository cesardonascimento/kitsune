use egui::{Color32, Response, Rounding, Stroke, Ui};

use crate::theme::{family_medium, Palette};

pub fn primary(ui: &mut Ui, palette: &Palette, label: &str, color: Color32) -> Response {
    let button = egui::Button::new(
        egui::RichText::new(label).font(egui::FontId::new(13.0, family_medium())).color(palette.accent_contrast),
    )
    .fill(color)
    .stroke(Stroke::NONE)
    .rounding(Rounding::same(8.0));
    ui.add(button)
}
