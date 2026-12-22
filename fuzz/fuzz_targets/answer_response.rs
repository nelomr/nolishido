// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the body of a response to the question type `branch-loans` of the sample catalog, with
//! its inputs `branch` and `most` given.

#![no_main]

use std::collections::BTreeMap;
use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nolishido_pack::{Answer, AnswerRequest, Catalog, PreviewError, parse_catalog, render_answer};

const SAMPLE_CATALOG: &[u8] =
    include_bytes!("../../crates/core/pack/tests/golden/sample_catalog.json");
const SEED: &[u8] = include_bytes!("../seeds/answer_response/valid");

/// The sample catalog, parsed once; ends the process when it is refused.
static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let Ok(catalog) = parse_catalog(SAMPLE_CATALOG) else {
        eprintln!("answer_response: the sample catalog is refused");
        std::process::abort();
    };
    catalog
});

/// A value for each input; `most` is one that only some of the recorded balances are over.
static INPUTS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    [("branch", "central"), ("most", "5.00")]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .into()
});

fn call(input: &[u8]) -> Result<Answer, PreviewError> {
    let request = AnswerRequest {
        type_id: "branch-loans",
        language: "en",
        inputs: &INPUTS,
        response: input,
    };
    render_answer(&CATALOG, &request)
}

fn require_accepted_seed() {
    let Ok(_) = call(SEED) else {
        eprintln!("answer_response: the valid seed is refused");
        std::process::abort();
    };
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    let _ = call(data);
});
