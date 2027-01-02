// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The neutral shell app's tray icon set.

// #region icons
use nolishido_shell::tray_icons::{StateIcons, TrayIcons};

const TEMPLATE_ICONS: StateIcons = StateIcons {
    idle: include_bytes!("../icons/tray/idle.png"),
    thinking: include_bytes!("../icons/tray/thinking.png"),
    success: include_bytes!("../icons/tray/success.png"),
    warning: include_bytes!("../icons/tray/warning.png"),
    error: include_bytes!("../icons/tray/error.png"),
    awaiting_signature: include_bytes!("../icons/tray/awaiting-signature.png"),
};

const CONTRAST_ICONS: StateIcons = StateIcons {
    idle: include_bytes!("../icons/tray/contrast/idle.png"),
    thinking: include_bytes!("../icons/tray/contrast/thinking.png"),
    success: include_bytes!("../icons/tray/contrast/success.png"),
    warning: include_bytes!("../icons/tray/contrast/warning.png"),
    error: include_bytes!("../icons/tray/contrast/error.png"),
    awaiting_signature: include_bytes!("../icons/tray/contrast/awaiting-signature.png"),
};

/// The neutral shell's own tray icon set.
pub const SHELL_TRAY_ICONS: TrayIcons = TrayIcons {
    template: TEMPLATE_ICONS,
    contrast: CONTRAST_ICONS,
};
// #endregion icons
