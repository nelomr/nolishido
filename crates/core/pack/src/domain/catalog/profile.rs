// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{LanguageText, Mode};

/// A kind of user that question types are chosen for.
#[derive(Debug)]
pub struct Profile {
    pub(crate) id: String,
    pub(crate) title: LanguageText,
    pub(crate) description: LanguageText,
    pub(crate) default_mode: Mode,
}

impl Profile {
    /// The id of the profile, unique among the profiles of its catalog.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The title of the profile in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn title(&self, language: &str) -> Option<&str> {
        self.title.get(language).map(String::as_str)
    }

    /// Who the profile is for, in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn description(&self, language: &str) -> Option<&str> {
        self.description.get(language).map(String::as_str)
    }

    /// The mode a user of the profile starts in.
    #[must_use]
    pub fn default_mode(&self) -> Mode {
        self.default_mode
    }
}
