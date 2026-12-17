// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Per-app tray icon sets: the PNG bytes of each tray state, one set per app.

use crate::tray_state::TrayState;

/// The PNG bytes of one icon variant, one named field per tray state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateIcons {
    pub idle: &'static [u8],
    pub thinking: &'static [u8],
    pub success: &'static [u8],
    pub warning: &'static [u8],
    pub error: &'static [u8],
    pub awaiting_signature: &'static [u8],
}

impl StateIcons {
    /// The PNG bytes of the icon for the given state.
    #[must_use]
    pub fn for_state(&self, state: TrayState) -> &'static [u8] {
        match state {
            TrayState::Idle => self.idle,
            TrayState::Thinking => self.thinking,
            TrayState::Success => self.success,
            TrayState::Warning => self.warning,
            TrayState::Error => self.error,
            TrayState::AwaitingSignature => self.awaiting_signature,
        }
    }
}

/// The two icon variants of an app: `template` on macOS, `contrast` on Windows and Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayIcons {
    pub template: StateIcons,
    pub contrast: StateIcons,
}
