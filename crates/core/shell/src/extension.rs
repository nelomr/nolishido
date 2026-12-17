// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Restricted wrapper handed to an app's extension: plugins and state only.

mod registrations;

pub use registrations::ExtensionRefusal;
pub(crate) use registrations::Registrations;

/// Lets an app register Tauri plugins and managed state, nothing else.
pub struct ShellExtension<R: tauri::Runtime> {
    builder: tauri::Builder<R>,
    registrations: Registrations,
}

impl<R: tauri::Runtime> ShellExtension<R> {
    pub(crate) fn new(builder: tauri::Builder<R>, registrations: Registrations) -> Self {
        Self {
            builder,
            registrations,
        }
    }

    /// Registers a Tauri plugin unless its name is already registered.
    #[must_use]
    pub fn plugin<P: tauri::plugin::Plugin<R> + 'static>(self, plugin: P) -> Self {
        let Self {
            builder,
            mut registrations,
        } = self;
        let builder = if registrations.claim_plugin(plugin.name()) {
            builder.plugin(plugin)
        } else {
            builder
        };
        Self::new(builder, registrations)
    }

    /// Manages a state value unless its type is already managed.
    #[must_use]
    pub fn manage<T: Send + Sync + 'static>(self, state: T) -> Self {
        let Self {
            builder,
            mut registrations,
        } = self;
        let accepted =
            registrations.claim_state(std::any::TypeId::of::<T>(), std::any::type_name::<T>());
        let builder = if accepted {
            builder.manage(state)
        } else {
            builder
        };
        Self::new(builder, registrations)
    }

    pub(crate) fn into_parts(self) -> (tauri::Builder<R>, Registrations) {
        (self.builder, self.registrations)
    }
}
