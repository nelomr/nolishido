// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Window and menu event handlers: close to tray, the `show` and `quit` items.

use tauri::menu::MenuEvent;
use tauri::{AppHandle, Manager, RunEvent, Runtime, WindowEvent};
use tauri_plugin_log::log::warn;

use crate::window_state::{save_main_window, save_tracked_main_window, track_main_window};

const MAIN_WINDOW_LABEL: &str = "main";

/// Handles run events: close to tray for `main`, window state saves and the macOS Dock reopen.
pub fn on_run_event<R: Runtime>(app: &AppHandle<R>, event: &RunEvent) {
    match event {
        RunEvent::WindowEvent { label, event, .. } if label == MAIN_WINDOW_LABEL => {
            on_main_window_event(app, event);
        }
        RunEvent::Exit => save_when_visible(app),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => focus_main_window(app),
        _ => {}
    }
}

fn on_main_window_event<R: Runtime>(app: &AppHandle<R>, event: &WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            save_main_window(app);
            hide_main_window(app);
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => track_main_window(app),
        _ => {}
    }
}

/// A visible window is captured; a hidden or minimized one writes its tracked bounds.
fn save_when_visible<R: Runtime>(app: &AppHandle<R>) {
    let visible = app
        .get_webview_window(MAIN_WINDOW_LABEL)
        .is_some_and(|window| window.is_visible().unwrap_or(false));
    if visible {
        save_main_window(app);
    } else {
        save_tracked_main_window(app);
    }
}

fn hide_main_window<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    if let Err(error) = window.hide() {
        warn!("failed to hide the main window: {error}");
    }
}

/// Dispatches the tray menu ids `show` and `quit`.
pub fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    match event.id().as_ref() {
        "show" => focus_main_window(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

/// Shows, unminimizes and focuses the window labelled `main`.
pub fn focus_main_window<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        warn!("main window not found to focus");
        return;
    };
    if let Err(error) = window.show() {
        warn!("failed to show the main window: {error}");
    }
    if let Err(error) = window.unminimize() {
        warn!("failed to unminimize the main window: {error}");
    }
    if let Err(error) = window.set_focus() {
        warn!("failed to focus the main window: {error}");
    }
}
