use egui::{Align, Layout};
use rust_i18n::t;

use crate::app::{KitsuneApp, Tab};
use crate::tailscale::PeerStatus;
use crate::theme::{family_medium, Palette};
use crate::ui::common::empty_state;
use crate::widgets;

pub(crate) fn render(app: &mut KitsuneApp, ui: &mut egui::Ui, palette: &Palette) {
    let Some(status) = app.status.clone() else {
        ui.label(egui::RichText::new(t!("common.loading_status")).color(palette.text_secondary));
        return;
    };

    let peers = status.peers_sorted();
    if peers.is_empty() {
        empty_state(ui, palette, &t!("peers.empty"));
        return;
    }

    for peer in peers {
        peer_row(app, ui, palette, peer);
        ui.add_space(8.0);
    }
}

fn peer_row(app: &mut KitsuneApp, ui: &mut egui::Ui, palette: &Palette, peer: &PeerStatus) {
    widgets::card(palette).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let dot = if peer.online { palette.success } else { palette.text_muted };
            widgets::status_dot(ui, dot, 8.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(peer.display_name()).font(egui::FontId::new(14.0, family_medium())).color(palette.text_primary));
                ui.label(egui::RichText::new(format!("{}  ·  {}", peer.primary_ip(), peer.os)).size(11.5).color(palette.text_secondary));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!app.busy, egui::Button::new(t!("peers.ping"))).clicked() {
                    app.tab = Tab::Tools;
                    app.ping_target = peer.display_name().to_owned();
                    app.dispatch_ping(peer.display_name().to_owned());
                }
                if peer.exit_node_option {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        widgets::status_dot(ui, palette.accent, 7.0);
                        ui.label(egui::RichText::new(t!("peers.exit_node_tag")).size(12.0).color(palette.text_secondary));
                    });
                }
            });
        });
    });
}
