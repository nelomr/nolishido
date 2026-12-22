// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Fixed words belong to the pack": the catalog gives the words an answer prints on its
//! own.

use serde_json::Value;

use crate::minimal_catalog::minimal_catalog_with;
use crate::{refusal, refused};

#[test]
fn missing_fixed_word_is_refused() {
    for word in ["yes", "no", "none", "not_available", "list_separator"] {
        let catalog = minimal_catalog_with(|catalog| {
            if let Value::Object(words) = &mut catalog["words"] {
                words.remove(word);
            }
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Reference", "/words")),
            "without {word}"
        );
    }
}
