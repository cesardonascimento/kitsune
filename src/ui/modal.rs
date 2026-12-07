use egui::{Align, Color32, Layout, Rounding};
use rust_i18n::t;

use crate::app::{Action, KitsuneApp};
use crate::tailscale::SwitchProfile;
use crate::theme::{family_semibold, Palette};
use crate::widgets;

enum ModalResult {
    None,
    Cancelled,
    Confirmed,
}

fn confirm_scaffold(
    ctx: &egui::Context,
    palette: &Palette,
    id_prefix: &str,
    title: &str,
    body: &str,
    confirm_label: &str,
    confirm_color: Color32,
) -> ModalResult {
    egui::Area::new(egui::Id::new(id_prefix).with("scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(0.0, 0.0))
        .movable(false)
        .show(ctx, |ui| {
            let screen = ctx.screen_rect();
            ui.allocate_response(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(screen, Rounding::ZERO, Color32::from_black_alpha(140));
        });

    let mut result = ModalResult::None;

    egui::Area::new(egui::Id::new(id_prefix).with("dialog"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .movable(false)
        .show(ctx, |ui| {
            widgets::card(palette).show(ui, |ui| {
                ui.set_width(320.0);
                ui.label(egui::RichText::new(title).font(egui::FontId::new(16.0, family_semibold())).color(palette.text_primary));
                ui.add_space(6.0);
                ui.label(egui::RichText::new(body).size(12.5).color(palette.text_secondary));
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui.button(t!("modal.cancel")).clicked() {
                        result = ModalResult::Cancelled;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button::primary(ui, palette, confirm_label, confirm_color).clicked() {
                            result = ModalResult::Confirmed;
                        }
                    });
                });
            });
        });

    result
}

pub(crate) fn confirm_switch_modal(app: &mut KitsuneApp, ctx: &egui::Context, palette: &Palette, profile: &SwitchProfile) {
    let any_selected = app.profiles.iter().any(|p| p.selected);
    let (title, verb) = if any_selected {
        (t!("modal.switch_title"), t!("modal.switch_verb"))
    } else {
        (t!("modal.login_title"), t!("modal.login_verb"))
    };
    let body = t!("modal.switch_body", account = profile.account, tailnet = profile.tailnet);

    match confirm_scaffold(ctx, palette, "confirm-switch", &title, &body, &verb, palette.accent) {
        ModalResult::None => {}
        ModalResult::Cancelled => app.confirm_switch = None,
        ModalResult::Confirmed => {
            app.dispatch(Action::SwitchProfile(profile.id.clone()));
            app.confirm_switch = None;
        }
    }
}

pub(crate) fn confirm_remove_modal(app: &mut KitsuneApp, ctx: &egui::Context, palette: &Palette, profile: &SwitchProfile) {
    let body = t!("modal.remove_body", account = profile.account, tailnet = profile.tailnet);

    match confirm_scaffold(ctx, palette, "confirm-remove", &t!("modal.remove_title"), &body, &t!("modal.remove_verb"), palette.danger) {
        ModalResult::None => {}
        ModalResult::Cancelled => app.confirm_remove = None,
        ModalResult::Confirmed => {
            app.dispatch(Action::RemoveProfile(profile.id.clone()));
            app.confirm_remove = None;
        }
    }
}
