// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Identity, data directory, oldest macOS and window of the neutral shell, read from its real
//! `tauri.conf.json`.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::Value;
use tauri::test::{MockRuntime, mock_builder};
use tauri::{Manager, Theme};

type TestResult = Result<(), Box<dyn Error>>;

fn build_app() -> Result<tauri::App<MockRuntime>, tauri::Error> {
    mock_builder().build(tauri::generate_context!())
}

/// Reads the `version` field of the frontend package, which is the single source of the app version.
fn package_version() -> Result<String, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../package.json");
    let text = fs::read_to_string(path)?;
    let rest = text
        .split("\"version\"")
        .nth(1)
        .ok_or("package.json has no version field")?;
    let start = rest.find('"').ok_or("version value does not open")? + 1;
    let length = rest[start..]
        .find('"')
        .ok_or("version value does not close")?;
    Ok(rest[start..start + length].to_owned())
}

#[test]
fn neutral_shell_identity_in_the_built_app() -> TestResult {
    let app = build_app()?;
    let config = app.config();

    assert_eq!(config.identifier, "com.nolishido.shell");
    assert_eq!(config.product_name.as_deref(), Some("Nolishido Core"));
    assert_eq!(config.version.as_deref(), Some(package_version()?.as_str()));
    Ok(())
}

#[test]
fn neutral_shell_data_directory_follows_its_identifier() -> TestResult {
    let app = build_app()?;

    let data_dir = app.path().app_data_dir()?;

    assert!(
        data_dir.ends_with("com.nolishido.shell"),
        "data directory was {}",
        data_dir.display()
    );
    Ok(())
}

/// Read from the file: the configuration embedded in the built app drops the macOS bundle settings.
#[test]
fn oldest_macos_of_the_neutral_shell() -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let config: Value = serde_json::from_str(&fs::read_to_string(path)?)?;

    assert_eq!(
        config["bundle"]["macOS"]["minimumSystemVersion"].as_str(),
        Some("13.3")
    );
    Ok(())
}

#[test]
fn window_of_each_app() -> TestResult {
    let app = build_app()?;
    let theme = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .and_then(|window| window.theme);

    assert_eq!(theme, Some(Theme::Light));
    Ok(())
}
