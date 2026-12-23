// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Unexpected errors of the main window, from its call to the log file. The logger and the count of
//! reports are of the process, so each of these tests needs one of its own, which nextest gives.

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use nolishido_shell::build_shell;
use nolishido_shell::logging::log_plugin;
use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::utils::config::AppDirectoriesOverride;
use tauri::webview::InvokeRequest;
use tauri::{App, Manager, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_log::log;

type TestResult = Result<(), Box<dyn Error>>;

/// The neutral shell with its main window, and a log directory of its own that goes away with it.
struct Shell {
    app: App<MockRuntime>,
    main: WebviewWindow<MockRuntime>,
    root: PathBuf,
}

impl Drop for Shell {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn open_shell() -> Result<Shell, Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("nolishido-ui-error-test-{}", std::process::id()));
    // What an earlier process with the same id left would be read as entries of this run.
    let _ = fs::remove_dir_all(&root);
    let mut context = tauri::generate_context!();
    context.config_mut().app.app_directories_override =
        Some(AppDirectoriesOverride::Root(root.clone()));
    let app = build_shell(mock_builder().plugin(log_plugin()), context)?;
    let main = WebviewWindowBuilder::new(&app, "main", tauri::WebviewUrl::default()).build()?;
    Ok(Shell { app, main, root })
}

/// Sends `report` as the page does. The answer is the refusal, if there is one.
fn send(shell: &Shell, report: &Value) -> Result<Result<(), Value>, Box<dyn Error>> {
    let request = InvokeRequest {
        cmd: "report_ui_error".into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        }
        .parse()?,
        body: InvokeBody::Json(json!({ "report": report })),
        headers: tauri::http::HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    };
    Ok(get_ipc_response(&shell.main, request).map(|_| ()))
}

fn log_text(shell: &Shell) -> Result<String, Box<dyn Error>> {
    log::logger().flush();
    let file = shell.app.path().app_log_dir()?.join("nolishido.log");
    fs::read_to_string(&file)
        .map_err(|error| format!("{} could not be read: {error}", file.display()).into())
}

/// The level and the text of each entry that is about errors of the window, in the order of the file.
fn ui_error_entries(shell: &Shell) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    const START: &str = "ui error";
    Ok(log_text(shell)?
        .lines()
        .filter_map(|line| line.find(START).map(|start| line.split_at(start)))
        .map(|(heading, text)| {
            let level = heading.trim_end().rsplit('[').next().unwrap_or_default();
            (level.trim_end_matches(']').to_owned(), text.to_owned())
        })
        .collect())
}

#[test]
fn error_on_its_way_to_the_log() -> TestResult {
    let shell = open_shell()?;

    let report = json!({ "name": "TypeError", "source": "vue-1", "at": "index-BX3kQ1.js:1:20431" });
    send(&shell, &report)?.map_err(|refusal| format!("the report was refused: {refusal}"))?;

    assert_eq!(
        ui_error_entries(&shell)?,
        [(
            "ERROR".to_owned(),
            "ui error name=TypeError source=vue-1 at=index-BX3kQ1.js:1:20431".to_owned()
        )]
    );
    Ok(())
}

#[test]
fn more_reports_than_the_limit() -> TestResult {
    let shell = open_shell()?;

    for number in 1..=150 {
        let report =
            json!({ "name": "Error", "source": "window", "at": format!("index.js:1:{number}") });
        send(&shell, &report)?
            .map_err(|refusal| format!("report {number} was refused: {refusal}"))?;
    }

    let mut expected: Vec<(String, String)> = (1..=100)
        .map(|number| {
            let text = format!("ui error name=Error source=window at=index.js:1:{number}");
            ("ERROR".to_owned(), text)
        })
        .collect();
    expected.push((
        "WARN".to_owned(),
        "ui error limit reached: the next ones of this run are not written".to_owned(),
    ));
    assert_eq!(ui_error_entries(&shell)?, expected);
    Ok(())
}

#[test]
fn report_with_the_message_of_the_error_is_refused() -> TestResult {
    let shell = open_shell()?;

    let report = json!({
        "name": "TypeError",
        "source": "vue-1",
        "at": "index-BX3kQ1.js:1:20431",
        "message": "words of the user",
    });
    let refusal = send(&shell, &report)?
        .err()
        .map_or_else(|| "none".to_owned(), |refusal| refusal.to_string());

    assert!(
        refusal.contains("unknown field `message`"),
        "refusal was {refusal}"
    );
    let text = log_text(&shell)?;
    assert!(!text.contains("words of the user"), "the log has {text}");
    Ok(())
}
