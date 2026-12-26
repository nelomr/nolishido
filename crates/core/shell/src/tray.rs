// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Tray wiring: installs the tray icon with its menu and applies state changes.

use crate::tray_icons::TrayIcons;
use crate::tray_state::{TrayState, tooltip};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::log::warn;

#[cfg(test)]
mod tests;

const TRAY_ID: &str = "main-tray";

/// Installs the tray in the idle state with the `show` and `quit` menu items.
///
/// # Errors
///
/// Returns the Tauri error when the icon, the menu or the tray cannot be built.
pub fn install_tray<R: Runtime>(app: &AppHandle<R>, icons: &TrayIcons) -> tauri::Result<()> {
    let state = TrayState::default();
    let name = &app.package_info().name;
    let show = MenuItem::with_id(app, "show", menu_text("Show", name), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", menu_text("Quit", name), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(&app.package_info().name, state))
        .menu(&menu);
    let builder = with_state_icon(builder, icons, state)?;
    left_click_focuses_window(builder).build(app)?;
    Ok(())
}

/// The text of the menu item that does `action` to `app`. In a menu a single `&` marks a mnemonic
/// and is not drawn, so each one of the name is written twice.
fn menu_text(action: &str, app: &str) -> String {
    format!("{action} {}", app.replace('&', "&&"))
}

/// Windows: a left click shows and focuses `main`, the right click opens the menu.
#[cfg(windows)]
fn left_click_focuses_window<R: Runtime>(builder: TrayIconBuilder<R>) -> TrayIconBuilder<R> {
    use crate::window_events::focus_main_window;
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};

    builder
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                focus_main_window(tray.app_handle());
            }
        })
}

/// macOS keeps the platform default (a click opens the menu); Linux does not support tray
/// click events or `show_menu_on_left_click` (tauri docs), so it keeps the default too.
#[cfg(not(windows))]
fn left_click_focuses_window<R: Runtime>(builder: TrayIconBuilder<R>) -> TrayIconBuilder<R> {
    builder
}

/// macOS draws the black glyph as a template that adapts to the menu bar.
#[cfg(target_os = "macos")]
fn with_state_icon<R: Runtime>(
    builder: TrayIconBuilder<R>,
    icons: &TrayIcons,
    state: TrayState,
) -> tauri::Result<TrayIconBuilder<R>> {
    Ok(builder.icon_templated(Image::from_bytes(icons.template.for_state(state))?))
}

/// Windows and Linux have no template support: the contrast variant is used.
#[cfg(not(target_os = "macos"))]
fn with_state_icon<R: Runtime>(
    builder: TrayIconBuilder<R>,
    icons: &TrayIcons,
    state: TrayState,
) -> tauri::Result<TrayIconBuilder<R>> {
    Ok(builder.icon(Image::from_bytes(icons.contrast.for_state(state))?))
}

/// Applies the state icon to an installed tray, as a template on macOS.
#[cfg(target_os = "macos")]
fn apply_state_icon<R: Runtime>(
    tray: &TrayIcon<R>,
    icons: &TrayIcons,
    state: TrayState,
) -> tauri::Result<()> {
    tray.set_icon_templated(Some(Image::from_bytes(icons.template.for_state(state))?))
}

/// Applies the contrast icon to an installed tray on Windows and Linux.
#[cfg(not(target_os = "macos"))]
fn apply_state_icon<R: Runtime>(
    tray: &TrayIcon<R>,
    icons: &TrayIcons,
    state: TrayState,
) -> tauri::Result<()> {
    tray.set_icon(Some(Image::from_bytes(icons.contrast.for_state(state))?))
}

/// Shows the given state on the tray: its platform icon and its tooltip.
///
/// Logs a warning and returns `Ok(())` when the tray or its icon set is not installed.
///
/// # Errors
///
/// Returns the Tauri error when the icon cannot be decoded or applied.
pub fn set_tray_state<R: Runtime>(app: &AppHandle<R>, state: TrayState) -> tauri::Result<()> {
    let (Some(tray), Some(icons)) = (app.tray_by_id(TRAY_ID), app.try_state::<TrayIcons>()) else {
        warn!("tray or tray icon set not installed, state change ignored");
        return Ok(());
    };
    apply_state_icon(&tray, &icons, state)?;
    tray.set_tooltip(Some(tooltip(&app.package_info().name, state)))
}
