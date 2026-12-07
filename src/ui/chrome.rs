use egui::{vec2, Align, Color32, CursorIcon, Layout, Rounding};
use rust_i18n::t;

use crate::app::KitsuneApp;
use crate::theme::Palette;
use crate::widgets::icon::{self, Icon};

pub(crate) const TITLEBAR_HEIGHT: f32 = 34.0;
pub(crate) const TERMINAL_BAR_HEIGHT: f32 = 28.0;

// ! Resets egui's drag/pointer state after handing a drag/resize off to the
// window manager -- without it, the next click anywhere in the app is
// silently swallowed.
fn handed_off_to_wm(ctx: &egui::Context) {
    ctx.stop_dragging();
    ctx.input_mut(|i| i.pointer = Default::default());
}

struct ResizeHandle {
    rect: egui::Rect,
    cursor: egui::CursorIcon,
    direction: egui::ResizeDirection,
}

pub(crate) fn resize_handles(ctx: &egui::Context) {
    use egui::{CursorIcon as Cur, ResizeDirection as Dir};

    let screen = ctx.screen_rect();
    let edge = 6.0;
    let corner = 12.0;

    let handles = [
        ResizeHandle {
            rect: egui::Rect::from_min_size(screen.min, egui::vec2(screen.width(), edge)),
            cursor: Cur::ResizeVertical,
            direction: Dir::North,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(egui::pos2(screen.min.x, screen.max.y - edge), egui::vec2(screen.width(), edge)),
            cursor: Cur::ResizeVertical,
            direction: Dir::South,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(screen.min, egui::vec2(edge, screen.height())),
            cursor: Cur::ResizeHorizontal,
            direction: Dir::West,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(egui::pos2(screen.max.x - edge, screen.min.y), egui::vec2(edge, screen.height())),
            cursor: Cur::ResizeHorizontal,
            direction: Dir::East,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(screen.min, egui::vec2(corner, corner)),
            cursor: Cur::ResizeNwSe,
            direction: Dir::NorthWest,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(egui::pos2(screen.max.x - corner, screen.min.y), egui::vec2(corner, corner)),
            cursor: Cur::ResizeNeSw,
            direction: Dir::NorthEast,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(egui::pos2(screen.min.x, screen.max.y - corner), egui::vec2(corner, corner)),
            cursor: Cur::ResizeNeSw,
            direction: Dir::SouthWest,
        },
        ResizeHandle {
            rect: egui::Rect::from_min_size(egui::pos2(screen.max.x - corner, screen.max.y - corner), egui::vec2(corner, corner)),
            cursor: Cur::ResizeNwSe,
            direction: Dir::SouthEast,
        },
    ];

    for (i, h) in handles.iter().enumerate() {
        egui::Area::new(egui::Id::new("resize-handle").with(i))
            .order(egui::Order::Foreground)
            .fixed_pos(h.rect.min)
            .movable(false)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(h.rect.size(), egui::Sense::drag());
                if ui.rect_contains_pointer(h.rect) {
                    ui.ctx().set_cursor_icon(h.cursor);
                }
                if response.drag_started() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::BeginResize(h.direction));
                    handed_off_to_wm(ui.ctx());
                }
            });
    }
}

pub(crate) fn titlebar(ui: &mut egui::Ui, palette: &Palette) {
    let rect = ui.max_rect();
    let drag = ui.interact(rect, ui.id().with("titlebar-drag"), egui::Sense::click_and_drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        handed_off_to_wm(ui.ctx());
    }
    if drag.double_clicked() {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }

    ui.horizontal_centered(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            window_button(ui, palette, Icon::Close, true, |ctx| {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            });
            window_button(ui, palette, Icon::WindowMaximize, false, |ctx| {
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            });
            window_button(ui, palette, Icon::WindowMinimize, false, |ctx| {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            });
        });
    });
}

fn window_button(ui: &mut egui::Ui, palette: &Palette, icon: Icon, danger: bool, on_click: impl FnOnce(&egui::Context)) {
    let size = vec2(44.0, TITLEBAR_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let bg = if hovered {
            if danger { palette.danger } else { palette.card_hover_bg }
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, Rounding::ZERO, bg);
        let icon_color = if hovered && danger { palette.accent_contrast } else { palette.text_secondary };
        let icon_size = 11.0;
        let icon_rect = egui::Rect::from_center_size(rect.center(), vec2(icon_size, icon_size));
        let mut icon_ui = ui.new_child(egui::UiBuilder::new().max_rect(icon_rect));
        icon::paint(&mut icon_ui, icon, icon_color, bg, icon_size);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if response.clicked() {
        on_click(ui.ctx());
    }
}

pub(crate) fn terminal_bar(app: &mut KitsuneApp, ui: &mut egui::Ui, palette: &Palette) {
    let rect = ui.max_rect();
    let response = ui.interact(rect, ui.id().with("terminal-bar-toggle"), egui::Sense::click());
    if response.clicked() {
        app.terminal_open = !app.terminal_open;
    }
    let hovered = ui.rect_contains_pointer(rect);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let text_color = if hovered { palette.text_primary } else { palette.text_secondary };

    ui.horizontal_centered(|ui| {
        ui.add_space(14.0);
        let (icon_rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
        let mut icon_ui = ui.new_child(egui::UiBuilder::new().max_rect(icon_rect));
        icon::paint(&mut icon_ui, Icon::Terminal, text_color, palette.sidebar_bg, 14.0);
        ui.add_space(8.0);
        ui.label(egui::RichText::new(t!("chrome.terminal")).size(12.0).color(text_color));
        if !app.terminal_log.is_empty() {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(format!("({})", app.terminal_log.len())).size(11.0).color(palette.text_muted));
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(14.0);
            let (chevron_rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
            let mut chevron_ui = ui.new_child(egui::UiBuilder::new().max_rect(chevron_rect));
            let chevron = if app.terminal_open { Icon::ChevronDown } else { Icon::ChevronUp };
            icon::paint(&mut chevron_ui, chevron, palette.text_muted, palette.sidebar_bg, 12.0);
        });
    });
}

pub(crate) fn terminal_content(app: &mut KitsuneApp, ui: &mut egui::Ui, palette: &Palette) {
    if app.terminal_log.is_empty() {
        ui.label(egui::RichText::new(t!("chrome.no_commands")).size(12.0).color(palette.text_muted));
        return;
    }
    egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
        for line in &app.terminal_log {
            let prompt_color = if line.success { palette.success } else { palette.danger };
            ui.label(egui::RichText::new(format!("$ {}", line.command)).monospace().size(12.0).color(prompt_color));
            let trimmed = line.output.trim();
            if !trimmed.is_empty() {
                ui.label(egui::RichText::new(trimmed).monospace().size(11.5).color(palette.text_secondary));
            }
            ui.add_space(6.0);
        }
    });
}
