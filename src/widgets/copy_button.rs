use egui::{pos2, vec2, Color32, Rect, Response, Rounding, Sense, Stroke, Ui};

use crate::theme::Palette;

pub fn copy_button(ui: &mut Ui, palette: &Palette, bg: Color32, copied: bool) -> Response {
    let size = 16.0;
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    if ui.is_rect_visible(rect) {
        let color = if copied {
            palette.success
        } else if response.hovered() {
            palette.accent
        } else {
            palette.text_muted
        };
        let painter = ui.painter();
        if copied {
            let c = rect.center();
            let stroke = Stroke::new(1.4_f32, color);
            let p1 = pos2(c.x - 4.0, c.y - 0.5);
            let p2 = pos2(c.x - 1.2, c.y + 3.0);
            let p3 = pos2(c.x + 4.5, c.y - 4.0);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
        } else {
            let stroke = Stroke::new(1.1_f32, color);
            let back = Rect::from_min_size(rect.min + vec2(1.0, 1.0), vec2(10.0, 10.0));
            let front = Rect::from_min_size(rect.min + vec2(4.5, 4.5), vec2(10.0, 10.0));
            painter.rect_stroke(back, Rounding::same(2.0), stroke);
            painter.rect_filled(front, Rounding::same(2.0), bg);
            painter.rect_stroke(front, Rounding::same(2.0), stroke);
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
