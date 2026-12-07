use rust_i18n::t;

use crate::app::KitsuneApp;
use crate::theme::Palette;
use crate::ui::common::{divider, toggle_row};
use crate::widgets;

pub(crate) fn render(app: &mut KitsuneApp, ui: &mut egui::Ui, palette: &Palette) {
    let Some(prefs) = app.prefs.clone() else {
        ui.label(egui::RichText::new(t!("preferences.loading")).color(palette.text_secondary));
        return;
    };

    widgets::card(palette).show(ui, |ui| {
        ui.set_width(ui.available_width());

        toggle_row(ui, palette, &t!("preferences.accept_dns_title"), &t!("preferences.accept_dns_subtitle"), None, |ui| {
            let mut v = prefs.accept_dns;
            if widgets::toggle_switch(ui, palette, &mut v).changed() {
                app.set_bool_pref("accept-dns", v);
            }
        });
        divider(ui, palette);

        toggle_row(
            ui, palette, &t!("preferences.accept_routes_title"), &t!("preferences.accept_routes_subtitle"),
            Some(&t!("preferences.accept_routes_help")),
            |ui| {
                let mut v = prefs.accept_routes;
                if widgets::toggle_switch(ui, palette, &mut v).changed() {
                    app.set_bool_pref("accept-routes", v);
                }
            },
        );
        divider(ui, palette);

        toggle_row(
            ui, palette, &t!("preferences.shields_up_title"), &t!("preferences.shields_up_subtitle"),
            Some(&t!("preferences.shields_up_help")),
            |ui| {
                let mut v = prefs.shields_up;
                if widgets::toggle_switch(ui, palette, &mut v).changed() {
                    app.set_bool_pref("shields-up", v);
                }
            },
        );
        divider(ui, palette);

        toggle_row(ui, palette, &t!("preferences.ssh_title"), &t!("preferences.ssh_subtitle"), None, |ui| {
            let mut v = prefs.run_ssh;
            if widgets::toggle_switch(ui, palette, &mut v).changed() {
                app.set_bool_pref("ssh", v);
            }
        });
        divider(ui, palette);

        toggle_row(ui, palette, &t!("preferences.webclient_title"), &t!("preferences.webclient_subtitle"), None, |ui| {
            let mut v = prefs.run_webclient;
            if widgets::toggle_switch(ui, palette, &mut v).changed() {
                app.set_bool_pref("webclient", v);
            }
        });
    });

    if !prefs.operator_user.is_empty() {
        ui.add_space(10.0);
        ui.label(egui::RichText::new(t!("preferences.operator_user", user = prefs.operator_user)).size(12.0).color(palette.text_muted));
    }
}
