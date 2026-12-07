use egui::{vec2, Sense, Stroke, Ui};

use crate::theme::{family_semibold, Palette};

pub fn help_icon(ui: &mut Ui, palette: &Palette, explanation: &str) {
    let diameter = 14.0;
    let (rect, response) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::click());
    let popup_id = response.id.with("help-popover");

    if response.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    }
    let open = ui.memory(|mem| mem.is_popup_open(popup_id));

    if ui.is_rect_visible(rect) {
        let color = if open || response.hovered() { palette.accent } else { palette.text_muted };
        let painter = ui.painter();
        painter.circle_stroke(rect.center(), diameter * 0.5 - 1.0, Stroke::new(1.0_f32, color));
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "?",
            egui::FontId::new(9.0, family_semibold()),
            color,
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    egui::popup::popup_below_widget(
        ui,
        popup_id,
        &response,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_max_width(240.0);
            ui.set_min_width(220.0);
            ui.label(egui::RichText::new(explanation).size(11.5).color(palette.text_secondary));
        },
    );
}
