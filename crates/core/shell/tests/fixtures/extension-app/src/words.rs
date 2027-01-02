// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A command of the app in a plugin of its own.

// #region words
use serde::Serialize;
use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

const MAX_CHARACTERS: usize = 10_000;

/// Why the text was refused. The page receives its name.
#[derive(Serialize)]
enum Refusal {
    TooLong,
}

#[tauri::command]
fn count_words(text: &str) -> Result<usize, Refusal> {
    if text.chars().count() > MAX_CHARACTERS {
        return Err(Refusal::TooLong);
    }
    Ok(text.split_whitespace().count())
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("words")
        .invoke_handler(tauri::generate_handler![count_words])
        .build()
}
// #endregion words
