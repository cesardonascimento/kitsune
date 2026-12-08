use std::sync::mpsc::{Receiver, Sender};

use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, SubMenu};
use ksni::blocking::TrayMethods;
use rust_i18n::t;

use crate::widgets::logo;

pub enum TrayCommand {
    ToggleConnection,
    SetExitNode(String),
    Quit,
}

pub struct AppTray {
    restore_tx: Sender<()>,
    command_tx: Sender<TrayCommand>,
    ctx: egui::Context,
    pub connected: bool,
    pub busy: bool,
    pub exit_node: Option<String>,
    pub exit_node_candidates: Vec<String>,
}

impl ksni::Tray for AppTray {
    fn id(&self) -> String {
        "kitsune".into()
    }

    fn title(&self) -> String {
        "Kitsune".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let pattern = if self.connected { logo::Pattern::Signature } else { logo::Pattern::Muted };
        vec![kitsune_icon(22, pattern), kitsune_icon(44, pattern)]
    }

    // ! Hands off to `App::update` via `restore_tx` instead of calling
    // `ctx.send_viewport_cmd` directly here: this runs on ksni's own thread,
    // and a direct cross-thread viewport command is unreliable in practice.
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.restore_tx.send(());
        self.ctx.request_repaint();
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let title = "Kitsune".to_owned();
        let description = match (&self.connected, &self.exit_node) {
            (true, Some(name)) => format!("{}: {name}", t!("status.exit_node")),
            (true, None) => t!("status.state_connected").into_owned(),
            (false, _) => t!("status.state_disconnected").into_owned(),
        };
        ksni::ToolTip { title, description, ..Default::default() }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let connection_label = if self.connected { t!("tray.disconnect") } else { t!("tray.connect") };
        let mut items = vec![
            StandardItem {
                label: t!("tray.open").into_owned(),
                activate: Box::new(|tray: &mut AppTray| {
                    let _ = tray.restore_tx.send(());
                    tray.ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
        ];
        if self.connected && self.exit_node_candidates.len() >= 2 {
            items.push(
                SubMenu {
                    label: t!("tray.exit_nodes").into_owned(),
                    submenu: self
                        .exit_node_candidates
                        .iter()
                        .map(|name| {
                            let checked = self.exit_node.as_deref() == Some(name.as_str());
                            let name_for_click = name.clone();
                            MenuItem::Checkmark(CheckmarkItem {
                                label: name.clone(),
                                checked,
                                activate: Box::new(move |tray: &mut AppTray| {
                                    let _ = tray
                                        .command_tx
                                        .send(TrayCommand::SetExitNode(name_for_click.clone()));
                                    tray.ctx.request_repaint();
                                }),
                                ..Default::default()
                            })
                        })
                        .collect(),
                    ..Default::default()
                }
                .into(),
            );
        } else if let Some(name) = self.connected.then_some(self.exit_node.as_deref()).flatten() {
            items.push(
                StandardItem {
                    label: format!("{}: {name}", t!("status.exit_node")),
                    enabled: false,
                    ..Default::default()
                }
                .into(),
            );
        }
        items.extend([
            StandardItem {
                label: connection_label.into_owned(),
                enabled: !self.busy,
                activate: Box::new(|tray: &mut AppTray| {
                    let _ = tray.command_tx.send(TrayCommand::ToggleConnection);
                    tray.ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: t!("tray.quit").into_owned(),
                activate: Box::new(|tray: &mut AppTray| {
                    let _ = tray.command_tx.send(TrayCommand::Quit);
                    tray.ctx.request_repaint();
                }),
                ..Default::default()
            }
            .into(),
        ]);
        items
    }
}

fn kitsune_icon(size: u32, pattern: logo::Pattern) -> ksni::Icon {
    let rgba = logo::rgba(size, (0xE9, 0xE7, 0xF2), pattern);
    let mut data = Vec::with_capacity(rgba.len());
    for &[r, g, b, a] in rgba.as_chunks::<4>().0 {
        data.extend_from_slice(&[a, r, g, b]);
    }
    ksni::Icon { width: size as i32, height: size as i32, data }
}

pub fn spawn(
    ctx: egui::Context,
) -> (Option<ksni::blocking::Handle<AppTray>>, Receiver<()>, Receiver<TrayCommand>) {
    let (restore_tx, restore_rx) = std::sync::mpsc::channel();
    let (command_tx, command_rx) = std::sync::mpsc::channel();
    let tray = AppTray {
        restore_tx,
        command_tx,
        ctx,
        connected: false,
        busy: false,
        exit_node: None,
        exit_node_candidates: Vec::new(),
    };
    // ! Flatpak's sandbox won't let the tray own its usual well-known D-Bus
    // name -- this still registers the tray, just via the connection's own
    // unique name instead, which the StatusNotifierItem spec also allows.
    let in_flatpak = std::env::var_os("FLATPAK_ID").is_some();
    match tray.disable_dbus_name(in_flatpak).spawn() {
        Ok(handle) => (Some(handle), restore_rx, command_rx),
        Err(err) => {
            eprintln!(
                "warning: system tray unavailable ({err}); \"minimize to tray\" will stay disabled"
            );
            (None, restore_rx, command_rx)
        }
    }
}
