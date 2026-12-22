// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The texts that tell the user something and ask nothing.

use std::sync::Arc;

use tauri::async_runtime;

use crate::ports::UpdatePrompt;

#[cfg(test)]
mod tests;

/// Shows `text` from a blocking thread and does not wait for it.
pub(super) fn tell(
    prompt: &Arc<dyn UpdatePrompt + Send + Sync>,
    text: impl FnOnce(&dyn UpdatePrompt) + Send + 'static,
) {
    let prompt = Arc::clone(prompt);
    async_runtime::spawn_blocking(move || text(prompt.as_ref()));
}
