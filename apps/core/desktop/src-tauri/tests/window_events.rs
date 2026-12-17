// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Close-to-tray of the neutral shell: `window_events::on_run_event` runs inside `app.run` on the
//! mock runtime (which discards `Builder::on_window_event` handlers).
//!
//! The mock cannot observe `hide`, `show`, focus or the tray, and its `request_exit` is
//! `unimplemented!()`, so Quit and Show are checked by hand (tasks.md 4.2). It does not emit
//! `Destroyed` for a closed window either, so the tauri window list never shrinks; what it does
//! show is whether the runtime dropped the window: it asks to exit once its last window is gone.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use nolishido_shell::{build_shell, window_events};
use tauri::test::{MockRuntime, mock_builder};
use tauri::{Manager, RunEvent, WebviewWindowBuilder};

type TestResult = Result<(), Box<dyn Error>>;

fn create_window(
    app: &tauri::App<MockRuntime>,
    label: &str,
) -> Result<tauri::WebviewWindow<MockRuntime>, tauri::Error> {
    WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::default()).build()
}

fn request_close(handle: &tauri::AppHandle<MockRuntime>, label: &str) {
    if let Some(window) = handle.get_webview_window(label) {
        let _ = window.close();
    }
}

fn request_destroy(handle: &tauri::AppHandle<MockRuntime>, label: &str) {
    if let Some(window) = handle.get_webview_window(label) {
        let _ = window.destroy();
    }
}

/// The mock loop only ends when no window is left, so tear down what remains.
fn destroy_all(handle: &tauri::AppHandle<MockRuntime>) {
    for label in handle.webview_windows().into_keys() {
        request_destroy(handle, &label);
    }
}

/// Builds the shell (its config creates `main` at setup) plus a window `other`. Once the app is
/// ready it closes `closed` and then destroys `destroyed`, and reports whether the runtime asked
/// to exit, which happens only when `closed` is really gone.
fn exit_requested_after(closed: &str, destroyed: &str) -> Result<bool, Box<dyn Error>> {
    let app = build_shell(mock_builder(), tauri::generate_context!())?;
    create_window(&app, "other")?;

    let (closed, destroyed) = (closed.to_owned(), destroyed.to_owned());
    let exit_requested = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&exit_requested);
    let mut close_handled = false;
    let mut cleared_after_close = 0;
    app.run(move |handle, event| {
        window_events::on_run_event(handle, &event);
        match event {
            RunEvent::Ready => {
                request_close(handle, &closed);
                request_destroy(handle, &destroyed);
            }
            RunEvent::WindowEvent {
                label,
                event: tauri::WindowEvent::CloseRequested { .. },
                ..
            } if label == closed => close_handled = true,
            RunEvent::ExitRequested { .. } if cleared_after_close < 2 => {
                seen.store(true, Ordering::SeqCst);
            }
            RunEvent::MainEventsCleared if close_handled => {
                cleared_after_close += 1;
                if cleared_after_close == 2 {
                    destroy_all(handle);
                }
            }
            _ => {}
        }
    });
    Ok(exit_requested.load(Ordering::SeqCst))
}

#[test]
fn close_hides_the_main_window_instead_of_destroying_it() -> TestResult {
    assert!(
        !exit_requested_after("main", "other")?,
        "the runtime dropped the main window on close(); close-to-tray must keep it alive"
    );
    Ok(())
}

#[test]
fn closing_a_window_other_than_main_closes_it_normally() -> TestResult {
    assert!(
        exit_requested_after("other", "main")?,
        "a non-main window survived close(); close-to-tray must apply to main only"
    );
    Ok(())
}
