// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Tray states and the table that maps each state to its icon and tooltip.

/// The closed set of states the tray can show, each with its own icon and tooltip label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayState {
    #[default]
    Idle,
    Thinking,
    Success,
    Warning,
    Error,
    AwaitingSignature,
}

impl TrayState {
    /// Every state, in declaration order.
    pub const ALL: [TrayState; 6] = [
        TrayState::Idle,
        TrayState::Thinking,
        TrayState::Success,
        TrayState::Warning,
        TrayState::Error,
        TrayState::AwaitingSignature,
    ];

    /// The `snake_case` id of the state.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            TrayState::Idle => "idle",
            TrayState::Thinking => "thinking",
            TrayState::Success => "success",
            TrayState::Warning => "warning",
            TrayState::Error => "error",
            TrayState::AwaitingSignature => "awaiting_signature",
        }
    }

    /// The English label of the state, which the tooltip shows when the tray is not at rest.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            TrayState::Idle => "Idle",
            TrayState::Thinking => "Thinking",
            TrayState::Success => "Success",
            TrayState::Warning => "Warning",
            TrayState::Error => "Error",
            TrayState::AwaitingSignature => "Awaiting signature",
        }
    }

    /// The file name of the state icon under `icons/tray/`.
    #[must_use]
    pub fn icon_file(self) -> &'static str {
        match self {
            TrayState::Idle => "idle.png",
            TrayState::Thinking => "thinking.png",
            TrayState::Success => "success.png",
            TrayState::Warning => "warning.png",
            TrayState::Error => "error.png",
            TrayState::AwaitingSignature => "awaiting-signature.png",
        }
    }
}

/// The tooltip for a state: the product name alone for `Idle`, else `"<product name> - <label>"`.
#[must_use]
pub fn tooltip(product_name: &str, state: TrayState) -> String {
    match state {
        TrayState::Idle => product_name.to_owned(),
        _ => format!("{product_name} - {}", state.label()),
    }
}
