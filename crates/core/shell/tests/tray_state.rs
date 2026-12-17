// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Tray states: the table that gives each state its id, label and tooltip.

use nolishido_shell::tray_state::{TrayState, tooltip};

#[test]
fn each_state_maps_to_its_id_label_and_tooltip() {
    let table = [
        (TrayState::Idle, "idle", "Idle"),
        (TrayState::Thinking, "thinking", "Thinking"),
        (TrayState::Success, "success", "Success"),
        (TrayState::Warning, "warning", "Warning"),
        (TrayState::Error, "error", "Error"),
        (
            TrayState::AwaitingSignature,
            "awaiting_signature",
            "Awaiting signature",
        ),
    ];

    assert_eq!(TrayState::ALL.len(), table.len());
    for (state, id, label) in table {
        assert!(TrayState::ALL.contains(&state));
        assert_eq!(state.as_str(), id);
        assert_eq!(state.label(), label);
        assert_eq!(
            tooltip("Nolishido Core", state),
            format!("Nolishido Core - {label}")
        );
    }
}

#[test]
fn the_tray_starts_idle() {
    assert_eq!(TrayState::default(), TrayState::Idle);
}
