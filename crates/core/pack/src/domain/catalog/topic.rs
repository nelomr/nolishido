// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::LanguageText;

/// A heading that question types are listed under.
#[derive(Debug)]
pub struct Topic {
    pub(crate) id: String,
    pub(crate) title: LanguageText,
}

impl Topic {
    /// The id of the topic, unique among the topics of its catalog.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The title of the topic in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn title(&self, language: &str) -> Option<&str> {
        self.title.get(language).map(String::as_str)
    }
}
