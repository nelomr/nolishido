// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Window state scenarios on the pure geometry module: plain displays, no Tauri runtime.

use nolishido_shell::window_geometry::{
    Display, LogicalRect, LogicalSize, PhysicalArea, Placement, SAVED_WINDOW_VERSION, SavedWindow,
    WindowSnapshot, encode, plan_restore, state_to_save,
};

const TOLERANCE: f64 = 1e-6;
const MINIMUM: LogicalSize = LogicalSize {
    width: 640.0,
    height: 480.0,
};

fn area(x: i32, y: i32, width: u32, height: u32) -> PhysicalArea {
    PhysicalArea {
        x,
        y,
        width,
        height,
    }
}

fn display(name: &str, work_area: PhysicalArea, scale_factor: f64) -> Display {
    Display {
        name: Some(name.to_owned()),
        work_area,
        scale_factor,
    }
}

fn required<T>(value: Option<T>, what: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("{what}: expected a value, got None"))
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> LogicalRect {
    LogicalRect {
        x,
        y,
        width,
        height,
    }
}

fn saved(display: &str, rect: LogicalRect, maximized: bool) -> SavedWindow {
    SavedWindow {
        version: SAVED_WINDOW_VERSION,
        display: Some(display.to_owned()),
        rect,
        maximized,
    }
}

fn saved_text(state: &SavedWindow) -> String {
    encode(state).unwrap_or_default()
}

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{what}: expected {expected}, got {actual}"
    );
}

fn assert_rect_close(actual: LogicalRect, expected: LogicalRect) {
    assert_close(actual.x, expected.x, "x");
    assert_close(actual.y, expected.y, "y");
    assert_close(actual.width, expected.width, "width");
    assert_close(actual.height, expected.height, "height");
}

fn assert_inside(rect: LogicalRect, work_area: (f64, f64)) {
    assert!(
        rect.x >= -TOLERANCE,
        "x {} is left of the work area",
        rect.x
    );
    assert!(rect.y >= -TOLERANCE, "y {} is above the work area", rect.y);
    assert!(
        rect.x + rect.width <= work_area.0 + TOLERANCE,
        "right edge {} is past the work area width {}",
        rect.x + rect.width,
        work_area.0
    );
    assert!(
        rect.y + rect.height <= work_area.1 + TOLERANCE,
        "bottom edge {} is past the work area height {}",
        rect.y + rect.height,
        work_area.1
    );
}

fn restore(state: &SavedWindow, displays: &[Display], primary: &Display) -> Option<Placement> {
    plan_restore(Some(&saved_text(state)), displays, primary, MINIMUM)
}

#[test]
fn window_state_is_restored() {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let side = display("Side", area(1920, 0, 2560, 1440), 2.0);
    let displays = [primary.clone(), side.clone()];
    let state = saved("Side", rect(100.0, 80.0, 900.0, 600.0), false);

    let placement = restore(&state, &displays, &primary);

    assert_eq!(
        placement,
        Some(Placement {
            display: side,
            rect: state.rect,
            maximized: false,
        })
    );
}

#[test]
fn off_screen_window_opens_inside_the_work_area() -> Result<(), String> {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let displays = [primary.clone()];
    let state = saved("Primary", rect(5000.0, -300.0, 900.0, 600.0), false);

    let placement = required(restore(&state, &displays, &primary), "placement")?;

    assert_eq!(placement.display, primary);
    assert_inside(placement.rect, (1920.0, 1080.0));
    assert_close(placement.rect.width, 900.0, "the size is kept");
    assert_close(placement.rect.height, 600.0, "the size is kept");

    Ok(())
}

#[test]
fn off_screen_window_opens_inside_a_scaled_work_area() -> Result<(), String> {
    // Logical work area is 1280 x 720 at scale 2.0; a wrong conversion would leave 5000 in range.
    let scaled = display("Scaled", area(0, 0, 2560, 1440), 2.0);
    let displays = [scaled.clone()];
    let off_screen = saved("Scaled", rect(5000.0, -300.0, 900.0, 600.0), false);
    let oversized = saved("Scaled", rect(0.0, 0.0, 2000.0, 1000.0), false);

    let moved = required(restore(&off_screen, &displays, &scaled), "moved placement")?;
    let shrunk = required(restore(&oversized, &displays, &scaled), "shrunk placement")?;

    assert_inside(moved.rect, (1280.0, 720.0));
    assert_close(moved.rect.width, 900.0, "the size is kept");
    assert_inside(shrunk.rect, (1280.0, 720.0));
    assert_close(shrunk.rect.width, 1280.0, "width fills the work area");
    assert_close(shrunk.rect.height, 720.0, "height fills the work area");

    Ok(())
}

#[test]
fn saved_size_below_the_minimum_opens_at_the_minimum() -> Result<(), String> {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let displays = [primary.clone()];
    let state = saved("Primary", rect(10.0, 10.0, 200.0, 150.0), false);

    let placement = required(restore(&state, &displays, &primary), "placement")?;

    assert_close(placement.rect.width, MINIMUM.width, "width");
    assert_close(placement.rect.height, MINIMUM.height, "height");
    assert_inside(placement.rect, (1920.0, 1080.0));

    Ok(())
}

#[test]
fn saved_display_is_gone() -> Result<(), String> {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let displays = [primary.clone()];
    let state = saved("Unplugged", rect(2500.0, 900.0, 900.0, 600.0), false);

    let placement = required(restore(&state, &displays, &primary), "placement")?;

    assert_eq!(placement.display, primary);
    assert_inside(placement.rect, (1920.0, 1080.0));

    Ok(())
}

#[test]
fn missing_or_corrupt_state_file() {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let displays = [primary.clone()];
    let valid = saved("Primary", rect(10.0, 10.0, 900.0, 600.0), false);
    let zero_width = saved("Primary", rect(10.0, 10.0, 0.0, 600.0), false);
    let zero_height = saved("Primary", rect(10.0, 10.0, 900.0, 0.0), false);
    let other_version = SavedWindow {
        version: SAVED_WINDOW_VERSION + 1,
        ..valid.clone()
    };

    // Guard against a stub that always answers `None`: the same inputs with a valid state restore.
    assert!(restore(&valid, &displays, &primary).is_some());
    assert_eq!(plan_restore(None, &displays, &primary, MINIMUM), None);
    assert_eq!(
        plan_restore(Some("not json {"), &displays, &primary, MINIMUM),
        None
    );
    assert_eq!(restore(&zero_width, &displays, &primary), None);
    assert_eq!(restore(&zero_height, &displays, &primary), None);
    assert_eq!(restore(&other_version, &displays, &primary), None);
}

#[test]
fn maximized_window_is_restored_maximized() -> Result<(), String> {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let displays = [primary.clone()];
    let last = saved("Primary", rect(120.0, 60.0, 900.0, 600.0), false);
    let maximized = WindowSnapshot {
        position: (0, 0),
        inner_size: (1920, 1080),
        scale_factor: 1.0,
        maximized: true,
        minimized: false,
        fullscreen: false,
    };

    let to_save = state_to_save(&maximized, &primary, Some(&last));

    assert_eq!(
        to_save,
        Some(SavedWindow {
            maximized: true,
            ..last.clone()
        })
    );
    let placement = required(
        restore(&required(to_save, "state to save")?, &displays, &primary),
        "placement",
    )?;
    assert!(placement.maximized);
    assert_rect_close(placement.rect, last.rect);

    Ok(())
}

#[test]
fn no_drift_across_scale_factors() -> Result<(), String> {
    // Values that are whole physical pixels at every scale, so any change is drift, not rounding.
    let start = rect(100.0, 60.0, 900.0, 600.0);
    for scale_factor in [1.0, 1.5, 2.0] {
        let shown = display("Shown", area(1920, 25, 2560, 1400), scale_factor);
        let displays = [shown.clone()];
        let first = saved("Shown", start, false);
        let mut current = first.clone();

        for round in 1..=3 {
            let placement = required(
                restore(&current, &displays, &shown),
                &format!("scale {scale_factor} round {round} restore"),
            )?;
            let snapshot = WindowSnapshot {
                position: placement.physical_position(),
                inner_size: placement.physical_size(),
                scale_factor,
                maximized: false,
                minimized: false,
                fullscreen: false,
            };
            current = required(
                state_to_save(&snapshot, &shown, None),
                &format!("scale {scale_factor} round {round} save"),
            )?;

            assert_eq!(current.display, first.display, "scale {scale_factor}");
            assert_eq!(current.maximized, first.maximized, "scale {scale_factor}");
            assert_rect_close(current.rect, first.rect);
        }
    }

    Ok(())
}

/// Rounds a non-negative value to the nearest integer; `as` casts are denied, so go through text.
fn round_to_u32(value: f64) -> Result<u32, String> {
    format!("{:.0}", value.round())
        .parse()
        .map_err(|error| format!("{value} does not round to u32: {error}"))
}

fn round_to_i32(value: f64) -> Result<i32, String> {
    format!("{:.0}", value.round())
        .parse()
        .map_err(|error| format!("{value} does not round to i32: {error}"))
}

#[test]
fn logical_placement_is_the_global_point_for_the_display() -> Result<(), String> {
    let shown = display("Shown", area(1920, 30, 2560, 1400), 2.0);
    let displays = [shown.clone()];
    let state = saved("Shown", rect(100.0, 60.0, 900.0, 600.0), false);

    let placement = required(restore(&state, &displays, &shown), "placement")?;

    // 1920 / 2 + 100 and 30 / 2 + 60: the work area origin in logical units plus the rect origin.
    let (x, y) = placement.logical_position();
    assert_close(x, 1060.0, "logical x");
    assert_close(y, 75.0, "logical y");
    let (width, height) = placement.logical_size();
    assert_close(width, 900.0, "logical width");
    assert_close(height, 600.0, "logical height");

    Ok(())
}

#[test]
fn no_drift_through_the_logical_path() -> Result<(), String> {
    let start = rect(100.0, 60.0, 900.0, 600.0);
    for scale_factor in [1.0, 1.5, 2.0] {
        let shown = display("Shown", area(1920, 30, 2560, 1400), scale_factor);
        let displays = [shown.clone()];
        let mut current = saved("Shown", start, false);

        for round in 1..=3 {
            let placement = required(
                restore(&current, &displays, &shown),
                &format!("scale {scale_factor} round {round} restore"),
            )?;
            let (x, y) = placement.logical_position();
            let (width, height) = placement.logical_size();
            let snapshot = WindowSnapshot {
                position: (
                    round_to_i32(x * scale_factor)?,
                    round_to_i32(y * scale_factor)?,
                ),
                inner_size: (
                    round_to_u32(width * scale_factor)?,
                    round_to_u32(height * scale_factor)?,
                ),
                scale_factor,
                maximized: false,
                minimized: false,
                fullscreen: false,
            };
            current = required(
                state_to_save(&snapshot, &shown, None),
                &format!("scale {scale_factor} round {round} save"),
            )?;

            assert_rect_close(current.rect, start);
        }
    }

    Ok(())
}

#[test]
fn fullscreen_window_reopens_at_its_normal_bounds() -> Result<(), String> {
    let primary = display("Primary", area(0, 0, 1920, 1080), 1.0);
    let displays = [primary.clone()];
    let last = saved("Primary", rect(120.0, 60.0, 900.0, 600.0), true);
    let fullscreen = WindowSnapshot {
        position: (0, 0),
        inner_size: (1920, 1080),
        scale_factor: 1.0,
        maximized: false,
        minimized: false,
        fullscreen: true,
    };

    let to_save = required(
        state_to_save(&fullscreen, &primary, Some(&last)),
        "state to save",
    )?;

    assert!(!to_save.maximized);
    assert_eq!(to_save.rect, last.rect);
    let placement = required(restore(&to_save, &displays, &primary), "placement")?;
    assert!(!placement.maximized);
    assert_rect_close(placement.rect, last.rect);

    Ok(())
}
