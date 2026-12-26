// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Tray states: the table that gives each state its id, label and tooltip.

use nolishido_shell::tray_state::{TrayState, tooltip};

#[test]
fn each_state_maps_to_its_id_label_and_tooltip() {
    let table = [
        (TrayState::Idle, "idle", "Idle", "Nolishido Core"),
        (
            TrayState::Thinking,
            "thinking",
            "Thinking",
            "Nolishido Core - Thinking",
        ),
        (
            TrayState::Success,
            "success",
            "Success",
            "Nolishido Core - Success",
        ),
        (
            TrayState::Warning,
            "warning",
            "Warning",
            "Nolishido Core - Warning",
        ),
        (TrayState::Error, "error", "Error", "Nolishido Core - Error"),
        (
            TrayState::AwaitingSignature,
            "awaiting_signature",
            "Awaiting signature",
            "Nolishido Core - Awaiting signature",
        ),
    ];

    assert_eq!(TrayState::ALL.len(), table.len());
    for (state, id, label, text) in table {
        assert!(TrayState::ALL.contains(&state));
        assert_eq!(state.as_str(), id);
        assert_eq!(state.label(), label);
        assert_eq!(tooltip("Nolishido Core", state), text);
    }
}

#[test]
fn app_starts_idle_in_the_tray() {
    let state = TrayState::default();

    assert_eq!(
        (state, tooltip("Nolishido Core", state).as_str()),
        (TrayState::Idle, "Nolishido Core"),
        "the tooltip at rest must be the name of the app, with nothing after it"
    );
}
