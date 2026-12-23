// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Deny-by-default IPC of the neutral shell: commands are checked against the capabilities of the
//! calling window, through the shell builder on the mock runtime.

use std::error::Error;
use std::fs;
use std::path::Path;

use nolishido_shell::build_shell;
use tauri::WebviewWindowBuilder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;

type TestResult = Result<(), Box<dyn Error>>;

fn build_app() -> Result<tauri::App<MockRuntime>, tauri::Error> {
    build_shell(mock_builder(), tauri::generate_context!())
}

fn create_window(
    app: &tauri::App<MockRuntime>,
    label: &str,
) -> Result<tauri::WebviewWindow<MockRuntime>, tauri::Error> {
    WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::default()).build()
}

fn invoke(
    window: &tauri::WebviewWindow<MockRuntime>,
    command: &str,
) -> Result<Result<tauri::ipc::InvokeResponseBody, serde_json::Value>, Box<dyn Error>> {
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        }
        .parse()?,
        body: InvokeBody::default(),
        headers: tauri::http::HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    };
    Ok(get_ipc_response(window, request))
}

/// Invokes `command` from the window `label` and describes the refusal, or that the call ran.
fn refusal(label: &str, command: &str) -> Result<String, Box<dyn Error>> {
    let app = build_app()?;
    let window = create_window(&app, label)?;
    Ok(match invoke(&window, command)? {
        Ok(body) => format!("none, {command} ran from window {label}: {body:?}"),
        Err(error) => error.to_string(),
    })
}

fn package_version() -> Result<String, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../package.json");
    let package: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let version = package["version"]
        .as_str()
        .ok_or("package.json has no version")?;
    Ok(version.to_owned())
}

#[test]
fn granted_command_succeeds() -> TestResult {
    let app = build_app()?;
    let main = create_window(&app, "main")?;

    let body = invoke(&main, "app_info")?
        .map_err(|error| format!("app_info was refused from main: {error}"))?;
    let info: serde_json::Value = body.deserialize()?;

    assert_eq!(info["identifier"], "com.nolishido.shell");
    assert_eq!(info["productName"], "Nolishido Core");
    assert_eq!(info["version"], package_version()?.as_str());
    Ok(())
}

#[test]
fn ungranted_command_is_refused() -> TestResult {
    for command in ["app_info", "report_ui_error"] {
        let error = refusal("other", command)?;

        assert!(
            error.contains("not allowed"),
            "refusal of {command} was {error}"
        );
    }
    Ok(())
}

#[test]
fn unknown_command_is_refused() -> TestResult {
    let error = refusal("main", "not_declared")?;

    assert!(error.contains("not allowed"), "refusal was {error}");
    Ok(())
}

#[test]
fn another_apps_command_is_unknown() -> TestResult {
    let app_command = refusal("main", "fixture_command")?;
    let plugin_command = refusal("main", "plugin:fixture|fixture_command")?;

    assert!(
        app_command.contains("not allowed"),
        "refusal was {app_command}"
    );
    assert!(
        plugin_command.contains("not allowed"),
        "refusal was {plugin_command}"
    );
    Ok(())
}

#[test]
fn core_api_call_is_refused() -> TestResult {
    let error = refusal("main", "plugin:window|close")?;

    assert!(error.contains("not allowed"), "refusal was {error}");
    Ok(())
}

#[test]
fn main_capability_grants_only_app_info_and_error_reports_to_the_main_window() -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities/main.json");
    let text = fs::read_to_string(&path).ok();
    assert!(
        text.is_some(),
        "capability file {} is missing",
        path.display()
    );
    let capability: serde_json::Value = serde_json::from_str(&text.unwrap_or_default())?;

    assert_eq!(capability["identifier"], "main");
    assert_eq!(capability["windows"], serde_json::json!(["main"]));
    assert_eq!(
        capability["permissions"],
        serde_json::json!(["allow-app-info", "allow-report-ui-error"])
    );
    Ok(())
}
