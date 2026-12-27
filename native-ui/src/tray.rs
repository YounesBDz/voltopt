//! Native Windows System Tray integration for VoltOpt v4.0.

use std::thread;
use std::time::Duration;

use crossbeam_channel::Sender;
use egui::{ViewportCommand, ViewportId};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{
    Icon as TrayIconImage, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Open,
    ToggleGamingMode,
    Exit,
}

pub struct SystemTrayHandle {
    _tray: TrayIcon,
}

impl SystemTrayHandle {
    pub fn create(ctx: egui::Context, tx: Sender<TrayAction>) -> Option<Self> {
        let open_item = MenuItem::with_id("open", "Open VoltOpt", true, None);
        let gaming_item = MenuItem::with_id("gaming", "Toggle Gaming Mode", true, None);
        let sep = PredefinedMenuItem::separator();
        let exit_item = MenuItem::with_id("exit", "Exit", true, None);

        let menu = Menu::new();
        let _ = menu.append_items(&[&open_item, &gaming_item, &sep, &exit_item]);

        let bytes = include_bytes!("../../src-tauri/icons/icon.png");
        let img = image::load_from_memory(bytes).ok()?.into_rgba8();
        let (w, h) = img.dimensions();
        let icon = TrayIconImage::from_rgba(img.into_raw(), w, h).ok()?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("VoltOpt — PC & Gaming Optimizer")
            .with_icon(icon)
            .build()
            .ok()?;

        let _ = thread::Builder::new()
            .name("voltopt-native-tray".into())
            .spawn(move || {
                let menu_rx = MenuEvent::receiver();
                let tray_rx = TrayIconEvent::receiver();

                loop {
                    while let Ok(ev) = menu_rx.try_recv() {
                        let action = match ev.id.0.as_str() {
                            "open" => Some(TrayAction::Open),
                            "gaming" => Some(TrayAction::ToggleGamingMode),
                            "exit" => Some(TrayAction::Exit),
                            _ => None,
                        };
                        if let Some(act) = action {
                            if act == TrayAction::Open || act == TrayAction::Exit {
                                ctx.send_viewport_cmd_to(
                                    ViewportId::ROOT,
                                    ViewportCommand::Visible(true),
                                );
                                ctx.send_viewport_cmd_to(
                                    ViewportId::ROOT,
                                    ViewportCommand::Minimized(false),
                                );
                                ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
                            }
                            let _ = tx.send(act);
                            ctx.request_repaint();
                        }
                    }

                    while let Ok(ev) = tray_rx.try_recv() {
                        let open = matches!(
                            ev,
                            TrayIconEvent::Click {
                                button: MouseButton::Left,
                                button_state: MouseButtonState::Up,
                                ..
                            } | TrayIconEvent::DoubleClick {
                                button: MouseButton::Left,
                                ..
                            }
                        );
                        if open {
                            ctx.send_viewport_cmd_to(
                                ViewportId::ROOT,
                                ViewportCommand::Visible(true),
                            );
                            ctx.send_viewport_cmd_to(
                                ViewportId::ROOT,
                                ViewportCommand::Minimized(false),
                            );
                            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
                            let _ = tx.send(TrayAction::Open);
                            ctx.request_repaint();
                        }
                    }

                    thread::sleep(Duration::from_millis(50));
                }
            });

        Some(Self { _tray: tray })
    }
}
