// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The tray icon set of the fixture app: one icon for every state and variant.

use nolishido_shell::tray_icons::{StateIcons, TrayIcons};

const ICON: StateIcons = StateIcons {
    idle: include_bytes!("../icons/32x32.png"),
    thinking: include_bytes!("../icons/32x32.png"),
    success: include_bytes!("../icons/32x32.png"),
    warning: include_bytes!("../icons/32x32.png"),
    error: include_bytes!("../icons/32x32.png"),
    awaiting_signature: include_bytes!("../icons/32x32.png"),
};

/// The tray icon set of the app.
pub const SHELL_TRAY_ICONS: TrayIcons = TrayIcons {
    template: ICON,
    contrast: ICON,
};
