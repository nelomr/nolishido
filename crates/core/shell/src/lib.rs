// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Neutral desktop shell library: reused by the neutral shell app and the official app.

mod commands;
pub mod extension;
mod logged_crates;
pub mod logging;
pub mod single_instance;
pub mod tray;
pub mod tray_icons;
pub mod tray_state;
mod ui_error_report;
pub mod window_events;
pub mod window_geometry;
pub mod window_state;

pub use extension::ShellExtension;

/// Builds the shell on the given builder and context, registering the app commands.
///
/// # Errors
///
/// Returns the Tauri error when the application fails to build.
pub fn build_shell<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
    context: tauri::Context<R>,
) -> tauri::Result<tauri::App<R>> {
    builder
        .invoke_handler(tauri::generate_handler![
            commands::app_info::app_info,
            commands::report_ui_error::report_ui_error
        ])
        .on_menu_event(|app, event| window_events::on_menu_event(app, &event))
        .build(context)
}

/// Runs the shell with the given Tauri context and tray icon set.
///
/// The log takes only the records of the `nolishido` crates and of the crate of the app, which the
/// context names. Those of any other crate are left out at every level.
///
/// # Errors
///
/// Returns the Tauri error when the application fails to start.
pub fn run_with(
    context: tauri::Context,
    tray_icons: tray_icons::TrayIcons,
) -> Result<(), tauri::Error> {
    run_with_extension(context, tray_icons, |extension| extension)
}

/// Registers the shell's managed state, plugins and setup on the builder and returns it with the
/// registrations seeded from them. The log also takes the records of the crate `app_crate`.
fn shell_builder<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
    app_crate: &str,
    tray_icons: tray_icons::TrayIcons,
) -> (tauri::Builder<R>, extension::Registrations) {
    let single_instance = single_instance::plugin::<R>();
    let log = logging::log_plugin_for::<R>(app_crate);
    let names = [
        tauri::plugin::Plugin::name(&single_instance),
        tauri::plugin::Plugin::name(&log),
    ];
    let builder = builder
        .manage(tray_icons)
        .plugin(single_instance)
        .plugin(log)
        .setup(move |app| {
            logging::log_startup(app.handle());
            tray::install_tray(app.handle(), &tray_icons)?;
            window_state::restore_main_window(app.handle());
            Ok(())
        });
    (builder, extension::Registrations::seeded(names))
}

/// Builds the shell with an app extension that registers plugins and state.
///
/// The log takes only the records of the `nolishido` crates and of the crate of the app, which the
/// context names. Those of any other crate are left out at every level.
///
/// # Errors
///
/// Returns [`tauri::Error::Setup`] wrapping an [`extension::ExtensionRefusal`] when the extension
/// registers a plugin name or state type already registered, before building; otherwise the
/// Tauri error when the application fails to build.
pub fn build_shell_with_extension<R, E>(
    builder: tauri::Builder<R>,
    context: tauri::Context<R>,
    tray_icons: tray_icons::TrayIcons,
    extension: E,
) -> tauri::Result<tauri::App<R>>
where
    R: tauri::Runtime,
    E: FnOnce(ShellExtension<R>) -> ShellExtension<R>,
{
    let (builder, registrations) =
        shell_builder(builder, context.package_info().crate_name, tray_icons);
    let (builder, registrations) =
        extension(ShellExtension::new(builder, registrations)).into_parts();
    if let Some(refusal) = registrations.into_refusal() {
        return Err(tauri::Error::Setup(
            Box::<dyn std::error::Error>::from(refusal).into(),
        ));
    }
    build_shell(builder, context)
}

/// Runs the shell with an app extension that registers plugins and state.
///
/// The log takes only the records of the `nolishido` crates and of the crate of the app, which the
/// context names. Those of any other crate are left out at every level.
///
/// # Errors
///
/// Returns the Tauri error when the application fails to start.
pub fn run_with_extension<E>(
    context: tauri::Context,
    tray_icons: tray_icons::TrayIcons,
    extension: E,
) -> Result<(), tauri::Error>
where
    E: FnOnce(ShellExtension<tauri::Wry>) -> ShellExtension<tauri::Wry>,
{
    let app =
        build_shell_with_extension(tauri::Builder::default(), context, tray_icons, extension)?;
    app.run(|app, event| window_events::on_run_event(app, &event));
    Ok(())
}
