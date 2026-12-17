// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Window state adapter between Tauri and `window_geometry`: reads the window, the displays and the
//! state file, calls the pure functions and applies the result.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::{AppHandle, Manager, Monitor, Runtime, WebviewWindow};
use tauri_plugin_log::log::warn;

use crate::window_geometry::{
    self, Display, LogicalSize, PhysicalArea, Placement, SavedWindow, WindowSnapshot,
};

const MAIN_WINDOW_LABEL: &str = "main";
const STATE_FILE_NAME: &str = "main-window-state.json";

/// The last known unmaximized state of `main`, kept so a maximized save still has its normal bounds.
#[derive(Default)]
pub struct LastUnmaximized(Mutex<Option<SavedWindow>>);

impl LastUnmaximized {
    fn get(&self) -> Option<SavedWindow> {
        if let Ok(guard) = self.0.lock() {
            guard.clone()
        } else {
            warn!("the last window state lock is poisoned; reading skipped");
            None
        }
    }

    fn set(&self, state: Option<SavedWindow>) {
        if let Ok(mut guard) = self.0.lock() {
            *guard = state;
        } else {
            warn!("the last window state lock is poisoned; update skipped");
        }
    }
}

/// Why a window state step failed.
#[derive(Debug)]
pub enum WindowStateError {
    /// Tauri refused a window, display or path call.
    Tauri(tauri::Error),
    /// The state file could not be read, created or written.
    Io(std::io::Error),
    /// The state could not be encoded.
    Encode(serde_json::Error),
    /// The window is on no display, so there is nothing to save.
    NoDisplay,
}

impl fmt::Display for WindowStateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tauri(error) => write!(formatter, "window call failed: {error}"),
            Self::Io(error) => write!(formatter, "window state file failed: {error}"),
            Self::Encode(error) => write!(formatter, "window state could not be encoded: {error}"),
            Self::NoDisplay => write!(formatter, "the window is on no display"),
        }
    }
}

impl std::error::Error for WindowStateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Tauri(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::Encode(error) => Some(error),
            Self::NoDisplay => None,
        }
    }
}

impl From<tauri::Error> for WindowStateError {
    fn from(error: tauri::Error) -> Self {
        Self::Tauri(error)
    }
}

impl From<std::io::Error> for WindowStateError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for WindowStateError {
    fn from(error: serde_json::Error) -> Self {
        Self::Encode(error)
    }
}

/// Restores the saved placement of `main` and shows it; a failure falls back to the default window.
pub fn restore_main_window<R: Runtime>(app: &AppHandle<R>) {
    app.manage(LastUnmaximized::default());
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        warn!("main window not found to restore");
        return;
    };
    if let Err(error) = place_main_window(app, &window) {
        warn!("failed to restore the main window state: {error}");
    }
    if let Err(error) = window.show() {
        warn!("failed to show the main window: {error}");
    }
}

/// Writes the current state of `main` to its file.
pub fn save_main_window<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    if let Err(error) = write_state(app, &window) {
        warn!("failed to save the main window state: {error}");
    }
}

/// Remembers the unmaximized bounds of `main` without writing the file.
pub fn track_main_window<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    if let Err(error) = track_state(app, &window) {
        warn!("failed to track the main window state: {error}");
    }
}

fn place_main_window<R: Runtime>(
    app: &AppHandle<R>,
    window: &WebviewWindow<R>,
) -> Result<(), WindowStateError> {
    let saved = read_state_text(&state_file_path(app)?);
    let displays: Vec<Display> = window
        .available_monitors()?
        .iter()
        .map(to_display)
        .collect();
    let Some(primary) = window.primary_monitor()?.as_ref().map(to_display) else {
        return Ok(());
    };
    let minimum = minimum_size(app);
    let Some(placement) =
        window_geometry::plan_restore(saved.as_deref(), &displays, &primary, minimum)
    else {
        return Ok(());
    };
    apply_placement(window, &placement)?;
    remember(app, &placement);
    Ok(())
}

fn read_state_text(path: &Path) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            warn!("failed to read the window state file: {error}");
            None
        }
    }
}

fn state_file_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, WindowStateError> {
    Ok(app.path().app_config_dir()?.join(STATE_FILE_NAME))
}

fn to_display(monitor: &Monitor) -> Display {
    let area = monitor.work_area();
    Display {
        name: monitor.name().cloned(),
        work_area: PhysicalArea {
            x: area.position.x,
            y: area.position.y,
            width: area.size.width,
            height: area.size.height,
        },
        scale_factor: monitor.scale_factor(),
    }
}

fn minimum_size<R: Runtime>(app: &AppHandle<R>) -> LogicalSize {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_WINDOW_LABEL);
    LogicalSize {
        width: config.and_then(|window| window.min_width).unwrap_or(0.0),
        height: config.and_then(|window| window.min_height).unwrap_or(0.0),
    }
}

#[cfg(target_os = "macos")]
fn apply_placement<R: Runtime>(
    window: &WebviewWindow<R>,
    placement: &Placement,
) -> Result<(), WindowStateError> {
    let (x, y) = placement.logical_position();
    let (width, height) = placement.logical_size();
    window.set_position(tauri::LogicalPosition::new(x, y))?;
    window.set_size(tauri::LogicalSize::new(width, height))?;
    maximize_when_saved(window, placement)
}

#[cfg(not(target_os = "macos"))]
fn apply_placement<R: Runtime>(
    window: &WebviewWindow<R>,
    placement: &Placement,
) -> Result<(), WindowStateError> {
    let (x, y) = placement.physical_position();
    let (width, height) = placement.physical_size();
    window.set_position(tauri::PhysicalPosition::new(x, y))?;
    window.set_size(tauri::PhysicalSize::new(width, height))?;
    maximize_when_saved(window, placement)
}

fn maximize_when_saved<R: Runtime>(
    window: &WebviewWindow<R>,
    placement: &Placement,
) -> Result<(), WindowStateError> {
    if placement.maximized {
        window.maximize()?;
    }
    Ok(())
}

fn remember<R: Runtime>(app: &AppHandle<R>, placement: &Placement) {
    let Some(last) = app.try_state::<LastUnmaximized>() else {
        return;
    };
    last.set(Some(SavedWindow {
        version: window_geometry::SAVED_WINDOW_VERSION,
        display: placement.display.name.clone(),
        rect: placement.rect,
        maximized: placement.maximized,
    }));
}

fn capture<R: Runtime>(
    window: &WebviewWindow<R>,
) -> Result<(WindowSnapshot, Display), WindowStateError> {
    let monitor = window
        .current_monitor()?
        .ok_or(WindowStateError::NoDisplay)?;
    let position = window.outer_position()?;
    let size = window.inner_size()?;
    let snapshot = WindowSnapshot {
        position: (position.x, position.y),
        inner_size: (size.width, size.height),
        scale_factor: window.scale_factor()?,
        maximized: window.is_maximized()?,
        minimized: window.is_minimized()?,
        fullscreen: window.is_fullscreen()?,
    };
    Ok((snapshot, to_display(&monitor)))
}

fn next_state<R: Runtime>(
    app: &AppHandle<R>,
    window: &WebviewWindow<R>,
) -> Result<Option<SavedWindow>, WindowStateError> {
    let (snapshot, display) = capture(window)?;
    let last = app
        .try_state::<LastUnmaximized>()
        .and_then(|state| state.get());
    Ok(window_geometry::state_to_save(
        &snapshot,
        &display,
        last.as_ref(),
    ))
}

fn track_state<R: Runtime>(
    app: &AppHandle<R>,
    window: &WebviewWindow<R>,
) -> Result<(), WindowStateError> {
    let state = next_state(app, window)?;
    if let Some(last) = app.try_state::<LastUnmaximized>() {
        last.set(state);
    }
    Ok(())
}

fn write_state<R: Runtime>(
    app: &AppHandle<R>,
    window: &WebviewWindow<R>,
) -> Result<(), WindowStateError> {
    let state = match next_state(app, window) {
        Err(WindowStateError::NoDisplay) => tracked_state(app),
        other => other?,
    };
    persist(app, state)
}

fn tracked_state<R: Runtime>(app: &AppHandle<R>) -> Option<SavedWindow> {
    app.try_state::<LastUnmaximized>()
        .and_then(|state| state.get())
}

/// Writes the tracked `LastUnmaximized` value of `main` without reading the window.
pub fn save_tracked_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Err(error) = persist(app, tracked_state(app)) {
        warn!("failed to save the tracked main window state: {error}");
    }
}

fn persist<R: Runtime>(
    app: &AppHandle<R>,
    state: Option<SavedWindow>,
) -> Result<(), WindowStateError> {
    let Some(state) = state else {
        return Ok(());
    };
    let text = window_geometry::encode(&state)?;
    let path = state_file_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, text)?;
    if let Some(last) = app.try_state::<LastUnmaximized>() {
        last.set(Some(state));
    }
    Ok(())
}
