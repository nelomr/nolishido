// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Registrations claimed by an extension: the first refusal is kept here.

use std::any::TypeId;
use std::collections::HashSet;
use std::fmt;

use crate::tray_icons::TrayIcons;

/// Names of the plugins Tauri registers itself at build, after the extension hook
/// (tauri 2.13.1 `app.rs:1387-1398`); Tauri exposes no API for them.
const TAURI_BUILT_IN_PLUGIN_NAMES: [&str; 9] = [
    "path",
    "event",
    "window",
    "webview",
    "app",
    "resources",
    "image",
    "menu",
    "tray",
];

/// Why an extension registration was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtensionRefusal {
    /// A plugin with this name is already registered.
    PluginNameTaken(&'static str),
    /// State of this type is already managed.
    StateTypeTaken(&'static str),
}

impl fmt::Display for ExtensionRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PluginNameTaken(name) => {
                write!(formatter, "plugin `{name}` is already registered")
            }
            Self::StateTypeTaken(name) => {
                write!(formatter, "state of type `{name}` is already managed")
            }
        }
    }
}

impl std::error::Error for ExtensionRefusal {}

/// Plugin names and state types already registered, plus the first refusal.
#[derive(Debug)]
pub struct Registrations {
    plugin_names: HashSet<&'static str>,
    state_types: HashSet<TypeId>,
    refusal: Option<ExtensionRefusal>,
}

impl Registrations {
    /// Starts from the shell's two plugin names, Tauri's built-in plugin names and the `TrayIcons`
    /// state.
    pub(crate) fn seeded(plugin_names: [&'static str; 2]) -> Self {
        Self {
            plugin_names: plugin_names
                .into_iter()
                .chain(TAURI_BUILT_IN_PLUGIN_NAMES)
                .collect(),
            state_types: HashSet::from([TypeId::of::<TrayIcons>()]),
            refusal: None,
        }
    }

    /// Claims a plugin name; `true` when the name is new and accepted, `false` when refused.
    pub(crate) fn claim_plugin(&mut self, name: &'static str) -> bool {
        if self.refusal.is_some() {
            return false;
        }
        let accepted = self.plugin_names.insert(name);
        if !accepted {
            self.refusal = Some(ExtensionRefusal::PluginNameTaken(name));
        }
        accepted
    }

    /// Claims a state type; `true` when the type is new and accepted, `false` when refused.
    pub(crate) fn claim_state(&mut self, type_id: TypeId, type_name: &'static str) -> bool {
        if self.refusal.is_some() {
            return false;
        }
        let accepted = self.state_types.insert(type_id);
        if !accepted {
            self.refusal = Some(ExtensionRefusal::StateTypeTaken(type_name));
        }
        accepted
    }

    /// Returns the first refusal kept, if any.
    pub(crate) fn into_refusal(self) -> Option<ExtensionRefusal> {
        self.refusal
    }
}
