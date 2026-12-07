use egui::{vec2, Sense, Ui};

use crate::theme::{family_semibold, Palette};

pub fn avatar(ui: &mut Ui, palette: &Palette, letter: char, diameter: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.circle_filled(rect.center(), diameter * 0.5, palette.accent);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            letter.to_uppercase().to_string(),
            egui::FontId::new(diameter * 0.46, family_semibold()),
            palette.accent_contrast,
        );
    }
}
