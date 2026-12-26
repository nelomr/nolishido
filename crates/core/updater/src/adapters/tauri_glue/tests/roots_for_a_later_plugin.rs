// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An app that starts with the updater and, after it, a plugin that looks for the root chain in its
//! own setup. The app runs on the mock runtime and has its files in a temporary directory; its
//! release location is a loopback server that finds nothing, since the first check begins at once.

use std::sync::mpsc::channel;

use tauri::Manager as _;
use tauri::plugin::Builder;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::utils::config::AppDirectoriesOverride;
use tempfile::TempDir;

use super::super::super::loopback_server::{response, serve};
use super::super::really_signed_root::really_signed_root;
use super::super::root_versions::{RootVersions, root_versions};
use super::super::signed_root::root_envelope;
use super::super::{RootChain, UpdaterConfig, init};
use super::RecordingPrompt;

/// The versions in force that the later plugin finds when an app with `embedded_root` starts,
/// `None` when it finds no root chain.
fn found_at_the_start(embedded_root: Vec<u8>) -> Option<RootVersions> {
    let directory = TempDir::new().expect("a temporary directory");
    let mut context = mock_context::<MockRuntime, _>(noop_assets());
    context.config_mut().app.app_directories_override =
        Some(AppDirectoriesOverride::Root(directory.path().to_owned()));
    let (looked, found) = channel();
    let later_plugin = Builder::<MockRuntime>::new("later")
        .setup(move |app, _api| {
            let chain = app.try_state::<RootChain>();
            looked.send(chain.map(|chain| root_versions(&chain.in_force())))?;
            Ok(())
        })
        .build();

    let _app = mock_builder()
        .plugin(init(UpdaterConfig {
            release_location: serve(|_| response("404 Not Found", "", b"")),
            embedded_root,
            prompt: Some(Box::new(RecordingPrompt::declining())),
        }))
        .plugin(later_plugin)
        .build(context)
        .expect("the app starts");
    found.try_recv().expect("the later plugin is set up")
}

#[test]
fn embedded_root_that_does_not_verify_gives_no_roots() {
    let refused = found_at_the_start(root_envelope(1));
    let verified = found_at_the_start(really_signed_root());

    assert_eq!(
        (refused, verified),
        (None, Some((1, Vec::new()))),
        "a later plugin must find no roots when the embedded one does not verify, and the embedded one when it does"
    );
}
