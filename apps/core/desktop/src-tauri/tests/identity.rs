// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Identity and data directory of the neutral shell, built from its real `tauri.conf.json`.

use std::error::Error;
use std::fs;
use std::path::Path;

use tauri::Manager;
use tauri::test::{MockRuntime, mock_builder};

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
