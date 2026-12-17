// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The shell's own tray icon set: the embedded bytes are the files under `icons/tray`.

use std::path::Path;

use nolishido_shell::tray_icons::StateIcons;
use nolishido_shell::tray_state::TrayState;
use nolishido_shell_desktop_lib::tray_icons::SHELL_TRAY_ICONS;
use tauri::image::Image;

/// The embedded bytes must be those of the files under `icons/tray`, so a swapped icon is caught.
fn assert_embeds_the_icon_files(state: TrayState) -> std::io::Result<()> {
    let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("icons/tray");
    assert_eq!(
        SHELL_TRAY_ICONS.template.for_state(state),
        std::fs::read(icons.join(state.icon_file()))?,
        "{state:?} embeds another icon"
    );
    assert_eq!(
        SHELL_TRAY_ICONS.contrast.for_state(state),
        std::fs::read(icons.join("contrast").join(state.icon_file()))?,
        "{state:?} embeds another contrast icon"
    );
    Ok(())
}

#[test]
fn every_state_embeds_the_icon_files() -> std::io::Result<()> {
    for state in TrayState::ALL {
        assert_embeds_the_icon_files(state)?;
    }
    Ok(())
}

/// No two states of one icon variant use the same bytes.
fn assert_no_two_states_share_an_icon(variant: &str, icons: StateIcons) {
    for (i, a) in TrayState::ALL.iter().enumerate() {
        for b in &TrayState::ALL[i + 1..] {
            assert_ne!(
                icons.for_state(*a),
                icons.for_state(*b),
                "{variant}: {a:?} and {b:?} share an icon"
            );
        }
    }
}

#[test]
fn every_state_has_its_own_decodable_32px_icon() {
    for state in TrayState::ALL {
        for bytes in [
            SHELL_TRAY_ICONS.template.for_state(state),
            SHELL_TRAY_ICONS.contrast.for_state(state),
        ] {
            let image = Image::from_bytes(bytes);
            assert!(image.is_ok(), "icon of {state:?} does not decode");
            let image = image.expect("checked above");
            assert_eq!((image.width(), image.height()), (32, 32), "{state:?}");
        }
    }
    assert_no_two_states_share_an_icon("template", SHELL_TRAY_ICONS.template);
    assert_no_two_states_share_an_icon("contrast", SHELL_TRAY_ICONS.contrast);
}
