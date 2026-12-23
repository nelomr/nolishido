// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The sample pack: a library with a type for each form of a request, and the ways the scenarios change it.
//! The inputs of `book-search` are not in alphabetical order, so the order of the type is told apart from
//! that of a map.

use std::collections::BTreeSet;
use std::error::Error;
use std::sync::Arc;

use nolishido_pack::VerifiedPack;
use nolishido_trust::ModuleId;
use serde_json::{Value, json};

use crate::signed_pack::loaded;

const SAMPLE_MANIFEST: &str = r#"{
  "format_version": 1,
  "id": "sample-pack",
  "publisher": "sample-publisher",
  "version": 1,
  "identity": { "name": { "en": "Sample pack" } },
  "catalog": {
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
        "is": "choice", "values": ["central", "north"], "aliases": { "Main Desk": "central" },
        "hint": { "en": "A branch of the library" }
      },
      "amount": { "is": "decimal", "hint": { "en": "An amount of money" } },
      "copy": {
        "is": "pattern", "pattern": "[A-Za-z0-9.]+", "hint": { "en": "A copy code, a dot and its shelf" }
      },
      "note": { "is": "pattern", "pattern": "(?:.|\\n)+", "hint": { "en": "Any text" } },
      "floor": { "is": "integer", "min": 0, "max": 99, "hint": { "en": "A floor" } },
      "isbn": {
        "is": "pattern", "pattern": "[0-9]{10}", "aliases": { "First Folio": "0306406152" },
        "hint": { "en": "The ten digits of a book" }
      },
      "item": { "is": "choice", "values": ["LAW"], "hint": { "en": "A thing to copy" } },
      "number": { "is": "integer", "min": 1, "max": 99, "hint": { "en": "How many" } }
    },
    "topics": [{ "id": "loans", "title": { "en": "Loans" } }],
    "profiles": [
      {
        "id": "reader", "title": { "en": "Reader" },
        "description": { "en": "Someone with a library card" }, "default_mode": "balanced"
      }
    ],
    "types": [
      {
        "id": "branch-loans", "topic": "loans", "profiles": ["reader"],
        "title": { "en": "Loans of a reader at a branch" },
        "examples": { "en": ["What do I have on loan at central?"] },
        "keywords": { "en": ["loans"] },
        "inputs": [
          {
            "name": "branch", "kind": "branch", "required": true,
            "description": { "en": "The branch to look up" },
            "send": { "in": "path", "name": "branch" }
          },
          {
            "name": "most", "kind": "amount", "required": false,
            "description": { "en": "The highest balance to accept" }
          }
        ],
        "routes": ["/v1/branches/{branch}/loans"],
        "answer": [
          { "text": { "en": "Loans: {count}" }, "values": { "count": { "path": "count", "as": "text" } } }
        ],
        "refusals": [
          {
            "over": { "path": "balance", "input": "most" },
            "answer": [
              {
                "text": { "en": "Your balance of {balance} is over your limit" },
                "values": { "balance": { "path": "balance", "as": "text" } }
              }
            ]
          }
        ]
      },
      {
        "id": "copy-status", "topic": "loans", "profiles": ["reader"],
        "title": { "en": "Where a copy is" },
        "examples": { "en": ["Where is the copy QA76.north?"] },
        "keywords": { "en": ["copy"] },
        "inputs": [
          {
            "name": "copy", "kind": "copy", "required": true,
            "description": { "en": "The copy to find" },
            "send": { "in": "query", "name": "code", "split": { "at": ".", "rest": "shelf" } }
          }
        ],
        "routes": ["/v1/copies"],
        "answer": [
          { "text": { "en": "State: {state}" }, "values": { "state": { "path": "state", "as": "text" } } }
        ]
      },
      {
        "id": "room-booking", "topic": "loans", "profiles": ["reader"],
        "title": { "en": "Booking a study room" },
        "examples": { "en": ["How do I book a study room?"] },
        "keywords": { "en": ["study room"] },
        "inputs": [],
        "routes": ["/v1/rooms"],
        "listed_only": true
      },
      {
        "id": "book-search", "topic": "loans", "profiles": ["reader"],
        "title": { "en": "Where a book is" },
        "examples": { "en": ["Where is the First Folio?"] },
        "keywords": { "en": ["book"] },
        "inputs": [
          {
            "name": "note", "kind": "note", "required": false,
            "description": { "en": "A word for the desk" },
            "send": { "in": "query", "name": "note" }
          },
          {
            "name": "most", "kind": "floor", "required": false,
            "description": { "en": "The highest floor to go to" }
          },
          {
            "name": "books", "kind": "isbn", "required": false, "max_items": 3,
            "description": { "en": "The books to find" },
            "send": { "in": "query", "name": "books" }
          },
          {
            "name": "book", "kind": "isbn", "required": false,
            "description": { "en": "The book to find" },
            "send": { "in": "query", "name": "book" }
          }
        ],
        "routes": ["/v1/books"],
        "answer": [
          { "text": { "en": "Floor: {floor}" }, "values": { "floor": { "path": "floor", "as": "text" } } }
        ],
        "refusals": [
          {
            "over": { "path": "floor", "input": "most" },
            "answer": [
              {
                "text": { "en": "It is on floor {floor}" },
                "values": { "floor": { "path": "floor", "as": "text" } }
              }
            ]
          }
        ]
      },
      {
        "id": "copy-order", "topic": "loans", "profiles": ["reader"],
        "title": { "en": "Copies to order" },
        "examples": { "en": ["How long do 5 copies of LAW take?"] },
        "keywords": { "en": ["copies"] },
        "inputs": [
          {
            "name": "item", "kind": "item", "required": false,
            "description": { "en": "What to copy" },
            "send": { "in": "query", "name": "item" }
          },
          {
            "name": "copies", "kind": "number", "required": false,
            "description": { "en": "How many copies" },
            "send": { "in": "query", "name": "copies" }
          }
        ],
        "routes": ["/v1/orders"],
        "answer": [
          { "text": { "en": "Days: {days}" }, "values": { "days": { "path": "days", "as": "text" } } }
        ]
      }
    ]
  },
  "api": { "hosts": ["api.example.org"] },
  "disclaimer": { "text": { "en": "Sample disclaimer." } },
  "required_modules": ["sample-module"]
}"#;

/// The place of `branch-loans` among the types.
pub const BRANCH_LOANS: usize = 0;
/// The place of `book-search` among the types.
pub const BOOK_SEARCH: usize = 3;
/// The place of `copy-order` among the types.
pub const COPY_ORDER: usize = 4;

/// The manifest of the sample pack changed by `edit`.
pub fn sample_manifest_with(edit: impl FnOnce(&mut Value)) -> Result<Value, serde_json::Error> {
    let mut manifest = serde_json::from_str(SAMPLE_MANIFEST)?;
    edit(&mut manifest);
    Ok(manifest)
}

/// The sample pack, loaded.
pub fn sample_pack() -> Result<Arc<VerifiedPack>, Box<dyn Error>> {
    sample_pack_with(|_| {})
}

/// The sample pack changed by `edit`, signed and loaded with a list of modules written by hand, which says
/// that every one it requires is built in.
pub fn sample_pack_with(
    edit: impl FnOnce(&mut Value),
) -> Result<Arc<VerifiedPack>, Box<dyn Error>> {
    let manifest = sample_manifest_with(edit)?;
    let modules: BTreeSet<ModuleId> = manifest["required_modules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|module| ModuleId::new(module.to_owned()))
        .collect();
    Ok(loaded(&manifest, &modules)?)
}

/// Makes the catalog of `manifest` one of schema 2 that says what is asked when `most` of `branch-loans` is
/// left out.
pub fn say_what_is_taken_without_most(manifest: &mut Value) {
    manifest["catalog"]["catalog_schema"] = json!(2);
    manifest["catalog"]["types"][BRANCH_LOANS]["inputs"][1]["when_left_out"] =
        json!({ "en": "Loans of any balance" });
}
