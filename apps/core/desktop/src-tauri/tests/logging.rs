// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Local logs of the neutral shell: the startup entry lands in the app log directory and rotation
//! bounds disk use. The log plugin installs a process-global logger that can be set only once, so
//! the app is built once per process and shared; the tests are serialised because both touch the
//! same log directory.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

use nolishido_shell::logging::{log_plugin, log_startup};
use tauri::test::{MockRuntime, mock_builder};
use tauri::utils::config::AppDirectoriesOverride;
use tauri::{AppHandle, Manager};
use tauri_plugin_log::log;

type TestResult = Result<(), Box<dyn Error>>;

const MIB: u64 = 1024 * 1024;
const LINE_PADDING: usize = 1000;

struct Fixture {
    handle: AppHandle<MockRuntime>,
    root: PathBuf,
    log_dir: PathBuf,
    version: String,
}

fn fixture() -> Result<&'static Fixture, String> {
    static FIXTURE: OnceLock<Result<Fixture, String>> = OnceLock::new();
    FIXTURE
        .get_or_init(|| build_fixture().map_err(|error| error.to_string()))
        .as_ref()
        .map_err(Clone::clone)
}

fn build_fixture() -> Result<Fixture, Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("nolishido-logging-test-{}", std::process::id()));
    // A stale root from an earlier run would skew the file counts; clear it before the app exists.
    let _ = fs::remove_dir_all(&root);
    let mut context = tauri::generate_context!();
    context.config_mut().app.app_directories_override =
        Some(AppDirectoriesOverride::Root(root.clone()));
    let app = mock_builder().plugin(log_plugin()).build(context)?;
    let log_dir = app.path().app_log_dir()?;
    let fixture = Fixture {
        handle: app.handle().clone(),
        root,
        log_dir,
        version: app.package_info().version.to_string(),
    };
    // The global logger outlives the app; keep the app alive so the handle stays valid.
    Box::leak(Box::new(app));
    Ok(fixture)
}

fn serialised() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn log_files(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.to_string_lossy().contains(".log") {
            files.push(path);
        }
    }
    Ok(files)
}

#[test]
fn logs_are_written_to_the_app_log_directory() -> TestResult {
    let _guard = serialised();
    let fixture = fixture()?;
    assert!(
        fixture.log_dir.starts_with(&fixture.root),
        "log dir {} is outside the temp dir {}",
        fixture.log_dir.display(),
        fixture.root.display()
    );

    log_startup(&fixture.handle);
    log::logger().flush();

    let needle = format!("startup version={}", fixture.version);
    let file = fixture.log_dir.join("nolishido.log");
    let content = fs::read_to_string(&file)
        .map_err(|error| format!("{} could not be read: {error}", file.display()))?;
    assert!(
        content.contains(&needle),
        "startup entry `{needle}` not found in {}",
        file.display()
    );
    Ok(())
}

#[test]
fn rotation_bounds_disk_use() -> TestResult {
    let _guard = serialised();
    let fixture = fixture()?;
    let padding = "x".repeat(LINE_PADDING);
    let lines = 31 * MIB / u64::try_from(LINE_PADDING)?;
    for index in 0..lines {
        log::info!(target: "nolishido_shell_desktop", "rotation probe {index} {padding}");
    }
    log::logger().flush();

    let files = log_files(&fixture.log_dir)?;
    // The active `nolishido.log` plus exactly the 5 rotated files `KeepSome(5)` keeps.
    let rotated = files
        .iter()
        .filter(|file| file.file_name().is_some_and(|name| name != "nolishido.log"))
        .count();
    assert_eq!(
        rotated, 5,
        "31 MiB must leave exactly 5 rotated files (KeepSome(5)): {files:?}"
    );
    assert_eq!(files.len(), 6, "active file plus 5 rotated: {files:?}");
    for file in &files {
        let size = fs::metadata(file)?.len();
        assert!(
            size <= 5 * MIB + 2048,
            "{} is {size} bytes, over the 5 MiB limit",
            file.display()
        );
    }
    Ok(())
}
