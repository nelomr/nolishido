// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Extension hook of the shell library: an app registers plugins and state through
//! `build_shell_with_extension`, its commands obey the calling window's capabilities, and a plugin
//! name or state type already registered is refused at build time. The helpers are duplicated from
//! `apps/core/desktop/src-tauri/tests/ipc_security.rs` on purpose.

use std::error::Error;

use nolishido_shell::{ShellExtension, build_shell_with_extension};
use shell_extension_fixture::{extend, tray_icons::SHELL_TRAY_ICONS as FIXTURE_TRAY_ICONS};
use tauri::WebviewWindowBuilder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::utils::config::AppDirectoriesOverride;
use tauri::webview::InvokeRequest;
use tauri_plugin_fixture::FixtureState;

type TestResult = Result<(), Box<dyn Error>>;

const FIXTURE_COMMAND: &str = "plugin:fixture|fixture_command";
const COUNT_WORDS: &str = "plugin:words|count_words";

/// The fixture context with a per-test identifier and app directories under a per-test temp dir.
fn context(test: &str) -> tauri::Context<MockRuntime> {
    let mut context = tauri::generate_context!();
    let root = std::env::temp_dir().join(format!(
        "nolishido-shell-extension-{test}-{}",
        std::process::id()
    ));
    context.config_mut().identifier = format!("com.example.fixture.{test}");
    context.config_mut().app.app_directories_override = Some(AppDirectoriesOverride::Root(root));
    context
}

fn build_app<E>(test: &str, extension: E) -> Result<tauri::App<MockRuntime>, tauri::Error>
where
    E: FnOnce(ShellExtension<MockRuntime>) -> ShellExtension<MockRuntime>,
{
    build_shell_with_extension(mock_builder(), context(test), FIXTURE_TRAY_ICONS, extension)
}

/// Builds the app with `extension` and describes the build error, or that the app was built.
fn build_refusal<E>(test: &str, extension: E) -> String
where
    E: FnOnce(ShellExtension<MockRuntime>) -> ShellExtension<MockRuntime>,
{
    match build_app(test, extension) {
        Ok(_app) => "none, the app was built".to_owned(),
        Err(error) => error.to_string(),
    }
}

/// An empty plugin with the given name.
fn named_plugin(name: &'static str) -> tauri::plugin::TauriPlugin<MockRuntime> {
    tauri::plugin::Builder::new(name).build()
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
    invoke_with(window, command, InvokeBody::default())
}

fn invoke_with(
    window: &tauri::WebviewWindow<MockRuntime>,
    command: &str,
    body: InvokeBody,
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
        body,
        headers: tauri::http::HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    };
    Ok(get_ipc_response(window, request))
}

#[test]
fn registered_and_granted_app_command_runs() -> TestResult {
    let app = build_app("registered-and-granted", extend)?;
    let main = create_window(&app, "main")?;

    let value = match invoke(&main, FIXTURE_COMMAND)? {
        Ok(body) => body.deserialize::<u32>().map_err(|error| error.to_string()),
        Err(error) => Err(format!("refused from main: {error}")),
    };
    assert_eq!(value, Ok(42), "{FIXTURE_COMMAND} did not return 42");

    let app_info = invoke(&main, "app_info")?;
    assert!(
        app_info.is_ok(),
        "app_info was refused from main: {app_info:?}"
    );
    Ok(())
}

#[test]
fn registered_but_ungranted_app_command_is_refused() -> TestResult {
    let app = build_app("registered-but-ungranted", extend)?;
    let main = create_window(&app, "main")?;
    let other = create_window(&app, "other")?;

    let registered = invoke(&main, FIXTURE_COMMAND)?;
    assert!(
        registered.is_ok(),
        "{FIXTURE_COMMAND} is not registered in the app, it was refused from main: {registered:?}"
    );

    let error = match invoke(&other, FIXTURE_COMMAND)? {
        Ok(body) => format!("none, {FIXTURE_COMMAND} ran from window other: {body:?}"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("not allowed"), "refusal was {error}");
    Ok(())
}

/// What the page of `window` gets when it asks for the words of `text`.
fn count_words(
    window: &tauri::WebviewWindow<MockRuntime>,
    text: &str,
) -> Result<Result<u32, serde_json::Value>, Box<dyn Error>> {
    let body = InvokeBody::Json(serde_json::json!({ "text": text }));
    Ok(match invoke_with(window, COUNT_WORDS, body)? {
        Ok(answer) => Ok(answer.deserialize()?),
        Err(error) => Err(error),
    })
}

#[test]
fn command_of_a_plugin_inside_the_app_answers_and_refuses_what_is_too_long() -> TestResult {
    let app = build_app("plugin-inside-the-app", extend)?;
    let main = create_window(&app, "main")?;

    assert_eq!(count_words(&main, "one two  three")?, Ok(3));
    assert_eq!(
        count_words(&main, &"é".repeat(10_001))?,
        Err(serde_json::json!("TooLong"))
    );
    assert_eq!(count_words(&main, &"é".repeat(10_000))?, Ok(1));
    Ok(())
}

#[test]
fn command_of_a_plugin_inside_the_app_is_refused_without_the_grant() -> TestResult {
    let app = build_app("plugin-inside-the-app-ungranted", extend)?;
    let other = create_window(&app, "other")?;

    let error = match count_words(&other, "one")? {
        Ok(words) => format!("none, {COUNT_WORDS} counted {words} from window other"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("not allowed"), "refusal was {error}");
    Ok(())
}

#[test]
fn plugin_with_a_registered_plugins_name_is_refused() {
    let log = build_refusal("plugin-name-log", |extension| {
        extension.plugin(named_plugin("log"))
    });
    assert!(
        log.contains("plugin `log` is already registered"),
        "refusal was {log}"
    );

    let single_instance = build_refusal("plugin-name-single-instance", |extension| {
        extension.plugin(named_plugin("single-instance"))
    });
    assert!(
        single_instance.contains("plugin `single-instance` is already registered"),
        "refusal was {single_instance}"
    );

    let duplicate = build_refusal("plugin-name-duplicate", |extension| {
        extension
            .plugin(named_plugin("dup"))
            .plugin(named_plugin("dup"))
    });
    assert!(
        duplicate.contains("plugin `dup` is already registered"),
        "refusal was {duplicate}"
    );

    let first = build_refusal("plugin-name-first-refusal", |extension| {
        extension
            .plugin(named_plugin("log"))
            .manage(FIXTURE_TRAY_ICONS)
    });
    assert!(
        first.contains("plugin `log` is already registered") && !first.contains("TrayIcons"),
        "the first refusal was not the one reported: {first}"
    );
}

#[test]
fn plugin_with_a_tauri_built_in_plugins_name_is_refused() {
    let menu = build_refusal("plugin-name-built-in-menu", |extension| {
        extension.plugin(named_plugin("menu"))
    });
    assert!(
        menu.contains("plugin `menu` is already registered"),
        "refusal was {menu}"
    );
}

#[test]
fn state_of_an_already_managed_type_is_refused() {
    let tray_icons = build_refusal("state-type-tray-icons", |extension| {
        extension.manage(FIXTURE_TRAY_ICONS)
    });
    assert!(
        tray_icons.contains("TrayIcons` is already managed"),
        "refusal was {tray_icons}"
    );

    let duplicate = build_refusal("state-type-duplicate", |extension| {
        extension.manage(FixtureState(1)).manage(FixtureState(2))
    });
    assert!(
        duplicate.contains("FixtureState` is already managed"),
        "refusal was {duplicate}"
    );

    let first = build_refusal("state-type-first-refusal", |extension| {
        extension
            .manage(FIXTURE_TRAY_ICONS)
            .plugin(named_plugin("log"))
    });
    assert!(
        first.contains("TrayIcons` is already managed") && !first.contains("plugin `log`"),
        "the first refusal was not the one reported: {first}"
    );
}
