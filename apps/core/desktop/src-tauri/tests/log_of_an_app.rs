// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whose records the log of an app takes, read from its file. The logger is of the process, so each
//! of these tests needs one of its own, which nextest gives.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use nolishido_shell::build_shell_with_extension;
use nolishido_shell::logging::log_plugin;
use nolishido_shell_desktop_lib::tray_icons::SHELL_TRAY_ICONS;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::utils::config::AppDirectoriesOverride;
use tauri::{App, Context, Manager};
use tauri_plugin_log::log::{self, Level};

type TestResult = Result<(), Box<dyn Error>>;

const RECORD_START: &str = "record of ";

/// A folder for the files of one app, which goes away with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("my-app-log-test-{}", std::process::id()));
        // What an earlier process with the same id left would be read as records of this run.
        let _ = fs::remove_dir_all(&root);
        Self(root)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The context of an app whose crate is `my-app`. Its identifier is of one test, since an app that
/// finds another instance of itself ends its process.
fn context_of_my_app(test: &str, root: &Path) -> Context<MockRuntime> {
    let mut context = mock_context(noop_assets());
    context.package_info_mut().crate_name = "my-app";
    context.config_mut().identifier = format!("com.example.my-app.{test}");
    context.config_mut().app.app_directories_override =
        Some(AppDirectoriesOverride::Root(root.to_owned()));
    context
}

/// The shell as an app builds it: nobody tells its log the name of the crate.
fn build_my_app(test: &str, folder: &Folder) -> tauri::Result<App<MockRuntime>> {
    build_shell_with_extension(
        mock_builder(),
        context_of_my_app(test, &folder.0),
        SHELL_TRAY_ICONS,
        |extension| extension,
    )
}

fn write_record(target: &str, level: Level) {
    log::log!(target: target, level, "{RECORD_START}{target}");
}

/// The targets of the records of a test that are in the log file, in its order.
fn targets_in_the_log(app: &App<MockRuntime>) -> Result<Vec<String>, Box<dyn Error>> {
    log::logger().flush();
    let file = app.path().app_log_dir()?.join("nolishido.log");
    let text = fs::read_to_string(&file)
        .map_err(|error| format!("{} could not be read: {error}", file.display()))?;
    Ok(text
        .lines()
        .filter_map(|line| line.split_once(RECORD_START))
        .map(|(_, target)| target.to_owned())
        .collect())
}

#[test]
fn record_of_another_crate_is_left_out() -> TestResult {
    let folder = Folder::new();
    let app = build_my_app("another-crate", &folder)?;

    for target in [
        "reqwest::connect",
        "hyper_util::client::legacy::client",
        "rustls_platform_verifier::verification::apple",
        // A module named as the app does not make its crate one of ours.
        "unforeseen::my_app",
    ] {
        write_record(target, Level::Error);
        write_record(target, Level::Debug);
    }

    let logged = targets_in_the_log(&app)?;
    assert!(logged.is_empty(), "the log has records of {logged:?}");
    Ok(())
}

#[test]
fn records_of_the_core_and_of_the_app_are_written() -> TestResult {
    let folder = Folder::new();
    let app = build_my_app("core-and-app", &folder)?;

    let targets = [
        "nolishido_updater::adapters",
        "my_app::window",
        "my_app_lib",
    ];
    for target in targets {
        write_record(target, Level::Info);
    }

    assert_eq!(targets_in_the_log(&app)?, targets);
    Ok(())
}

#[test]
fn name_that_only_begins_like_one_of_ours_is_left_out() -> TestResult {
    let folder = Folder::new();
    let app = build_my_app("only-begins-like", &folder)?;

    write_record("nolishidox", Level::Info);
    write_record("my_apple", Level::Info);

    let logged = targets_in_the_log(&app)?;
    assert!(logged.is_empty(), "the log has records of {logged:?}");
    Ok(())
}

#[test]
fn log_with_no_app_crate_takes_the_core_alone() -> TestResult {
    let folder = Folder::new();
    let app = mock_builder()
        .plugin(log_plugin())
        .build(context_of_my_app("no-app-crate", &folder.0))?;

    for target in ["nolishido::window", "nolishido_updater", "my_app"] {
        write_record(target, Level::Info);
    }

    assert_eq!(
        targets_in_the_log(&app)?,
        ["nolishido::window", "nolishido_updater"]
    );
    Ok(())
}
