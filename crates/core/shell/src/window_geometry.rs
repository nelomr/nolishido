// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure window state logic: decode and encode, display selection, clamping and unit conversion.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The only state format version this module reads and writes.
pub const SAVED_WINDOW_VERSION: u32 = 1;

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicalArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// A connected display: its name, work area and scale factor.
#[derive(Debug, Clone, PartialEq)]
pub struct Display {
    pub name: Option<String>,
    pub work_area: PhysicalArea,
    pub scale_factor: f64,
}

/// A size in logical units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalSize {
    pub width: f64,
    pub height: f64,
}

/// A rectangle in logical units, relative to the origin of a display's work area.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The persisted window state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedWindow {
    pub version: u32,
    pub display: Option<String>,
    pub rect: LogicalRect,
    pub maximized: bool,
}

/// The window as read from the platform: outer position and inner size in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSnapshot {
    pub position: (i32, i32),
    pub inner_size: (u32, u32),
    pub scale_factor: f64,
    pub maximized: bool,
    pub minimized: bool,
    pub fullscreen: bool,
}

/// Where and how to open the window.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub display: Display,
    pub rect: LogicalRect,
    pub maximized: bool,
}

impl Placement {
    /// Position in logical units: the work area origin over the display scale, plus the rect origin.
    #[must_use]
    pub fn logical_position(&self) -> (f64, f64) {
        let origin = self.display.work_area;
        let scale = self.display.scale_factor;
        (
            f64::from(origin.x) / scale + self.rect.x,
            f64::from(origin.y) / scale + self.rect.y,
        )
    }

    /// Position in physical pixels: the work area origin plus the rect origin times the display scale.
    #[must_use]
    pub fn physical_position(&self) -> (i32, i32) {
        let origin = self.display.work_area;
        let scale = self.display.scale_factor;
        (
            round_to_i32(f64::from(origin.x) + self.rect.x * scale),
            round_to_i32(f64::from(origin.y) + self.rect.y * scale),
        )
    }

    /// Size in logical units.
    #[must_use]
    pub fn logical_size(&self) -> (f64, f64) {
        (self.rect.width, self.rect.height)
    }

    /// Size in physical pixels: the rect size times the display scale, rounded.
    #[must_use]
    pub fn physical_size(&self) -> (u32, u32) {
        let scale = self.display.scale_factor;
        (
            round_to_u32(self.rect.width * scale),
            round_to_u32(self.rect.height * scale),
        )
    }
}

/// Rounds to the nearest integer; goes through text because `as` casts are denied.
///
/// The work-area fit only yields values inside the range, so a value that does not fit
/// (never produced in practice) falls back to zero.
fn round_to_i32(value: f64) -> i32 {
    format!("{:.0}", value.round()).parse().unwrap_or_default()
}

/// Same as [`round_to_i32`] for unsigned sizes.
fn round_to_u32(value: f64) -> u32 {
    format!("{:.0}", value.round()).parse().unwrap_or_default()
}

/// Why a saved state text was refused.
#[derive(Debug)]
pub enum DecodeError {
    /// The text is not valid JSON for [`SavedWindow`].
    Json(serde_json::Error),
    /// The text parsed but its values are not acceptable.
    Invalid,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "window state is not valid JSON: {error}"),
            Self::Invalid => write!(formatter, "window state has invalid values"),
        }
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Invalid => None,
        }
    }
}

/// Decodes the state file text.
///
/// # Errors
///
/// Returns [`DecodeError::Json`] for malformed text and [`DecodeError::Invalid`] for a wrong version
/// or unusable rect values.
pub fn decode(text: &str) -> Result<SavedWindow, DecodeError> {
    let state: SavedWindow = serde_json::from_str(text).map_err(DecodeError::Json)?;
    if state.version == SAVED_WINDOW_VERSION && is_usable(state.rect) {
        Ok(state)
    } else {
        Err(DecodeError::Invalid)
    }
}

fn is_usable(rect: LogicalRect) -> bool {
    [rect.x, rect.y, rect.width, rect.height]
        .iter()
        .all(|value| value.is_finite())
        && rect.width > 0.0
        && rect.height > 0.0
}

/// Encodes the state as the file text.
///
/// # Errors
///
/// Returns the serialization error.
pub fn encode(state: &SavedWindow) -> Result<String, serde_json::Error> {
    serde_json::to_string(state)
}

/// The first display named `name`, else `primary`.
#[must_use]
pub fn select_display<'a>(
    displays: &'a [Display],
    name: Option<&str>,
    primary: &'a Display,
) -> &'a Display {
    name.and_then(|wanted| {
        displays
            .iter()
            .find(|display| display.name.as_deref() == Some(wanted))
    })
    .unwrap_or(primary)
}

/// The work area of the display in logical units.
#[must_use]
pub fn work_area_size(display: &Display) -> LogicalSize {
    LogicalSize {
        width: f64::from(display.work_area.width) / display.scale_factor,
        height: f64::from(display.work_area.height) / display.scale_factor,
    }
}

/// Fits the rect inside the work area, never below the minimum.
#[must_use]
pub fn fit_to_work_area(
    rect: LogicalRect,
    work_area: LogicalSize,
    minimum: LogicalSize,
) -> LogicalRect {
    let width = rect.width.min(work_area.width).max(minimum.width);
    let height = rect.height.min(work_area.height).max(minimum.height);
    LogicalRect {
        x: rect.x.min(work_area.width - width).max(0.0),
        y: rect.y.min(work_area.height - height).max(0.0),
        width,
        height,
    }
}

/// Plans the restore from the saved text; `None` keeps the configured default window.
#[must_use]
pub fn plan_restore(
    saved: Option<&str>,
    displays: &[Display],
    primary: &Display,
    minimum: LogicalSize,
) -> Option<Placement> {
    let state = decode(saved?).ok()?;
    let display = select_display(displays, state.display.as_deref(), primary);
    let rect = fit_to_work_area(state.rect, work_area_size(display), minimum);
    Some(Placement {
        display: display.clone(),
        rect,
        maximized: state.maximized,
    })
}

/// The state to persist for the window; `None` when there is nothing to save.
#[must_use]
pub fn state_to_save(
    window: &WindowSnapshot,
    display: &Display,
    last_unmaximized: Option<&SavedWindow>,
) -> Option<SavedWindow> {
    if window.fullscreen {
        return last_unmaximized.map(|last| SavedWindow {
            maximized: false,
            ..last.clone()
        });
    }
    if window.minimized {
        return last_unmaximized.cloned();
    }
    if !window.maximized {
        return Some(captured(window, display, false));
    }
    Some(match last_unmaximized {
        Some(last) => SavedWindow {
            maximized: true,
            ..last.clone()
        },
        None => captured(window, display, true),
    })
}

fn captured(window: &WindowSnapshot, display: &Display, maximized: bool) -> SavedWindow {
    let origin = display.work_area;
    let scale = display.scale_factor;
    SavedWindow {
        version: SAVED_WINDOW_VERSION,
        display: display.name.clone(),
        rect: LogicalRect {
            x: f64::from(window.position.0 - origin.x) / scale,
            y: f64::from(window.position.1 - origin.y) / scale,
            width: f64::from(window.inner_size.0) / window.scale_factor,
            height: f64::from(window.inner_size.1) / window.scale_factor,
        },
        maximized,
    }
}
