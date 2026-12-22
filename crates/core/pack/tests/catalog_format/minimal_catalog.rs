// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The minimal catalog: only the members a catalog must have, for one question type that says whether
//! a branch is open; and the ways the scenarios change it.

use serde_json::{Value, json};

/// The text of the minimal catalog. The scenarios that expect a line and a column count them here.
pub const MINIMAL_CATALOG: &str = r#"{
  "catalog_schema": 1,
  "languages": ["en"],
  "words": {
    "yes": { "en": "yes" },
    "no": { "en": "no" },
    "none": { "en": "none" },
    "not_available": { "en": "not available" },
    "list_separator": { "en": ", " }
  },
  "kinds": {
    "branch": {
      "is": "choice",
      "values": ["central", "north"],
      "hint": { "en": "The name of a branch" }
    }
  },
  "topics": [
    { "id": "hours", "title": { "en": "Opening hours" } }
  ],
  "profiles": [
    {
      "id": "visitor",
      "title": { "en": "Visitor" },
      "description": { "en": "Someone who visits a branch" },
      "default_mode": "balanced"
    }
  ],
  "types": [
    {
      "id": "branch-hours",
      "topic": "hours",
      "profiles": ["visitor"],
      "title": { "en": "Opening hours of a branch" },
      "examples": { "en": ["Is the central branch open now?"] },
      "keywords": { "en": ["opening hours"] },
      "inputs": [
        {
          "name": "branch",
          "kind": "branch",
          "required": true,
          "description": { "en": "The branch to look up" },
          "send": { "in": "path", "name": "branch" }
        }
      ],
      "routes": ["/v1/branches/{branch}"],
      "answer": [
        {
          "text": { "en": "Open now: {open}" },
          "values": {
            "open": { "path": "open", "as": "flag" }
          }
        }
      ]
    }
  ]
}"#;

/// A change a scenario makes to the minimal catalog.
pub type Edit = fn(&mut Value);

/// The text of the minimal catalog changed by `edit`.
pub fn minimal_catalog_with(edit: impl FnOnce(&mut Value)) -> Result<String, serde_json::Error> {
    let mut catalog = serde_json::from_str(MINIMAL_CATALOG)?;
    edit(&mut catalog);
    Ok(catalog.to_string())
}

/// Adds `entry` at the end of `list`.
pub fn append(list: &mut Value, entry: Value) {
    if let Value::Array(entries) = list {
        entries.push(entry);
    }
}

/// Adds to the question type an optional input of the kind `kind`, named `name` and sent in the query
/// under the same name.
pub fn append_query_input(catalog: &mut Value, name: &str, kind: &str) {
    append(
        &mut catalog["types"][0]["inputs"],
        json!({
            "name": name,
            "kind": kind,
            "required": false,
            "description": { "en": "Narrows the answer" },
            "send": { "in": "query", "name": name }
        }),
    );
}

/// Declares `languages` and gives every text exactly those languages, each with the English text.
pub fn declare_languages(catalog: &mut Value, languages: &[&str]) {
    give_every_text(catalog, languages);
    catalog["languages"] = json!(languages);
}

fn give_every_text(member: &mut Value, languages: &[&str]) {
    match member {
        Value::Object(members) => {
            if let Some(english) = members.remove("en") {
                members.extend(
                    languages
                        .iter()
                        .map(|language| ((*language).to_owned(), english.clone())),
                );
            }
            for inner in members.values_mut() {
                give_every_text(inner, languages);
            }
        }
        Value::Array(entries) => {
            for entry in entries {
                give_every_text(entry, languages);
            }
        }
        _ => {}
    }
}
