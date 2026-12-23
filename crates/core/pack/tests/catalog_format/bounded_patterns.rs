// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Bounded patterns": a pattern holds only the syntax every host runs alike, and its
//! counts add up to at most 256, with at most 32 groups one inside another. Each pattern is that of a kind no input uses.

use serde_json::{Value, json};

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
        (r"[\xC0-\xDE]", None),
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

/// The refusals of the minimal catalog with the kind `room`, `kind` with a hint, in schema 1 and in
/// schema 2.
fn refusals_in_both_schemas(
    kind: &Value,
) -> Result<[Option<(String, String)>; 2], serde_json::Error> {
    let refusal_in = |schema: u64| {
        minimal_catalog_with(|catalog| {
            catalog["catalog_schema"] = json!(schema);
            catalog["kinds"]["room"] = kind.clone();
            catalog["kinds"]["room"]["hint"] = json!({ "en": "The name of a room" });
        })
        .map(|catalog| refusal(&catalog))
    };
    Ok([refusal_in(1)?, refusal_in(2)?])
}

#[test]
fn groups_32_deep_are_accepted_whatever_each_holds() {
    // Each group is repeated and holds an alternation, with three things in a row in one side; so does
    // what is outside them all, and the innermost thing is repeated.
    let groups = (0..32).fold("x+".to_owned(), |inner, _| format!("(?:a|b{inner}c)*"));
    let pattern = format!("a|b{groups}c");
    let deepest = format!("{}xx{}", "b".repeat(33), "c".repeat(33));
    let without_its_end = format!("{}xx{}", "b".repeat(33), "c".repeat(32));

    for (case, example, expected) in [
        ("a value of the deepest group", deepest, None),
        (
            "the same without its end",
            without_its_end,
            Some(refused("Catalog.Kind", "/kinds/room/example")),
        ),
    ] {
        // The alias makes the pattern be judged in any case too.
        let kind = json!({
            "is": "pattern", "pattern": pattern, "example": example, "aliases": { "A": "a" }
        });
        let refusals = refusals_in_both_schemas(&kind).expect("the minimal catalog is JSON");

        assert_eq!(refusals, [expected.clone(), expected], "{case}");
    }
}

#[test]
fn groups_33_deep_are_refused() {
    let nested =
        |depth: usize, inner: &str| format!("{}{inner}{}", "(?:".repeat(depth), ")".repeat(depth));
    let too_deep = Some(refused("Catalog.Pattern", "/kinds/room/pattern"));

    for (case, pattern, expected) in [
        ("33 groups", nested(33, "a"), too_deep.clone()),
        (
            "32 groups and parentheses that open none",
            nested(32, r"\([(]"),
            None,
        ),
        (
            "33 groups and parentheses that close none",
            nested(32, r"\)[)](?:a)"),
            too_deep,
        ),
        ("33 groups in a row", "(?:a)".repeat(33), None),
    ] {
        let kind = json!({ "is": "pattern", "pattern": pattern });
        let refusals = refusals_in_both_schemas(&kind).expect("the minimal catalog is JSON");

        assert_eq!(refusals, [expected.clone(), expected], "{case}");
    }
}

#[test]
fn repetition_after_another_is_refused() {
    let repetitions = ["*", "+", "?", "{2}"];

    for first in repetitions {
        for second in repetitions {
            let pattern = format!("a{first}{second}");
            let catalog = catalog_with_pattern(&pattern).expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&catalog),
                Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
                "{pattern}"
            );
        }
    }
}

#[test]
fn one_repetition_after_a_character_an_escape_a_class_or_a_group_is_accepted() {
    // A count follows no group.
    for (repeated, repetitions) in [
        ("a", ["*", "+", "?", "{2}"].as_slice()),
        (r"\*", &["*", "+", "?", "{2}"]),
        ("[*+?]", &["*", "+", "?", "{2}"]),
        ("(?:a+)", &["*", "+", "?"]),
    ] {
        for repetition in repetitions {
            let pattern = format!("{repeated}{repetition}");
            let catalog = catalog_with_pattern(&pattern).expect("the minimal catalog is JSON");

            assert_eq!(refusal(&catalog), None, "{pattern}");
        }
    }
}

#[test]
fn code_of_an_ascii_character_is_refused() {
    for pattern in [
        r"\x41",
        r"\u0041",
        r"\U00000041",
        r"[\x41]",
        r"[\u0041]",
        r"[\U00000041]",
        r"[\x41-\x5A]{3}",
        r"[A-\x5A]",
        r"[\x41-\xE9]",
        r"\x7F",
    ] {
        let catalog = catalog_with_pattern(pattern).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Pattern", "/kinds/room/pattern")),
            "{pattern}"
        );
    }
}

#[test]
fn code_of_a_character_outside_ascii_matches_it() {
    // `\x80` is the lowest. An escaped backslash starts no code.
    for (pattern, value, other_value) in [
        (r"\x80|\xE9", "é", "è"),
        (r"\u00E9", "é", "è"),
        (r"\U000000E9", "é", "è"),
        (r"[\x80-\xE9]", "é", "ê"),
        (r"\\x41", r"\x41", "A"),
        (r"[\\x41]", "x", "A"),
    ] {
        for (example, expected) in [
            (value, None),
            (
                other_value,
                Some(refused("Catalog.Kind", "/kinds/room/example")),
            ),
        ] {
            let kind = json!({ "is": "pattern", "pattern": pattern, "example": example });
            let refusals = refusals_in_both_schemas(&kind).expect("the minimal catalog is JSON");

            assert_eq!(
                refusals,
                [expected.clone(), expected],
                "{pattern} with {example}"
            );
        }
    }
}

#[test]
fn alias_of_a_pattern_with_codes_is_judged_in_any_case() {
    for (target, expected) in [
        (
            "ARé",
            Some(refused("Catalog.Kind", "/kinds/room/aliases/laé")),
        ),
        ("LAé", None),
    ] {
        let kind = json!({
            "is": "pattern", "pattern": r"[A-Z]{2}[\xE0-\xE9]", "aliases": { "laé": target }
        });
        let refusals = refusals_in_both_schemas(&kind).expect("the minimal catalog is JSON");

        assert_eq!(refusals, [expected.clone(), expected], "laé for {target}");
    }
}
