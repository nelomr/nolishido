// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Bounded patterns": a pattern holds only the syntax every host runs alike, and its
//! counts add up to at most 256. Each pattern is that of a kind no input uses.

use serde_json::json;

use crate::minimal_catalog::minimal_catalog_with;
use crate::{refusal, refused};

/// The minimal catalog with the kind `room`, whose pattern is `pattern`.
fn catalog_with_pattern(pattern: &str) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["kinds"]["room"] = json!({
            "is": "pattern", "pattern": pattern, "hint": { "en": "The name of a room" }
        });
    })
}

#[test]
fn pattern_the_engine_cannot_run_is_refused() {
    // `a)|(?:b` compiles once it is wrapped in a group, where it would escape the anchors.
    for (case, pattern) in [
        ("a look-ahead", "(?=a)a"),
        ("a back-reference", r"a\1"),
        ("an inline flag", "(?i)a"),
        ("an unbalanced parenthesis", "a)|(?:b"),
        ("a Unicode class", r"\pL"),
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
            "{case}: {pattern}"
        );
    }
}

#[test]
fn counts_add_up_to_the_limit() {
    for (pattern, expected) in [
        ("[a-z]{1,200}-[0-9]{56}", None),
        (
            "[a-z]{1,200}-[0-9]{57}",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{pattern}");
    }
}

#[test]
fn counts_cannot_multiply() {
    for pattern in ["(?:a{9}){9}", "a{9}{9}", "^{2}"] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
            "{pattern}"
        );
    }
}

#[test]
fn braces_that_are_not_a_count() {
    let catalog = catalog_with_pattern(r"[{(]{2}\{300\}").expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn escaped_backslash_before_a_count() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["kinds"]["room"] = json!({
            "is": "pattern", "pattern": r"\\x{2}", "hint": { "en": "The name of a room" },
            "example": r"\xx"
        });
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn class_or_escape_that_could_hide_a_count_is_refused() {
    for pattern in ["[]a]", "[^]a]", "[[:alpha:]]", r"\x{41}"] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
            "{pattern}"
        );
    }
}

#[test]
fn plain_group_is_refused() {
    for (pattern, expected) in [
        (
            "(north|south)-wing",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
        ("(?:north|south)-wing", None),
        (r"[(]\(", None),
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{pattern}");
    }
}

#[test]
fn class_takes_a_caret_escaped_brackets_and_codes_without_braces() {
    for (pattern, expected) in [
        ("[^^]", None),
        (r"[\[\]]", None),
        (r"[\x41-\x5A]", None),
        (
            r"[\x{41}]",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{pattern}");
    }
}

#[test]
fn count_holds_only_digits_and_one_comma() {
    // The engine alone would accept the spaces.
    for (pattern, expected) in [
        ("a{2}", None),
        ("a{2,}", None),
        ("a{2,3}", None),
        (
            "a{ 2}",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
        (
            "a{2 }",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{pattern}");
    }
}

#[test]
fn pattern_has_1_to_512_printable_ascii_characters() {
    let longest = "a".repeat(512);
    let too_long = "a".repeat(513);
    for (case, pattern, expected) in [
        (
            "no character",
            "",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
        ("512 characters", longest.as_str(), None),
        (
            "513 characters",
            too_long.as_str(),
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
        (
            "a character that is not ASCII",
            "café",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
        (
            "a control character",
            "a\tb",
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
        ),
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "{case}");
    }
}
