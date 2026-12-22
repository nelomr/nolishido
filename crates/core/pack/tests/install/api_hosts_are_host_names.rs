// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "API hosts are host names": each pack names one host, which its publisher allows, is
//! signed by the sample publisher and is listed in the registry index, so only the form of the host can
//! refuse it.

use std::error::Error;

use serde_json::json;

use crate::acquired_chain::installed_from;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::sample_pack::SAMPLE_PUBLISHER_ID;

/// The code of the refusal when the sample pack naming only `host` is installed and its publisher allows
/// that host; `Ok` when it is accepted. The outer error is a fixture failure.
fn installed_naming(host: &str) -> Result<Result<(), String>, Box<dyn Error>> {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("api".to_owned(), json!({ "hosts": [host] }));
    })?;
    Ok(installed_from(SAMPLE_PUBLISHER_ID, host, &envelope)?)
}

#[test]
fn text_that_is_no_host_name_is_refused() {
    let hosts = [
        "API.example.org",
        "localhost",
        "127.0.0.1",
        "a.0x7f",
        "api.example.org:443",
        "café.example.org",
        "a..example.org",
        "api.example.org.",
        "-a.example.org",
        "a-.example.org",
    ];

    let results = hosts.map(|host| {
        let install = installed_naming(host).expect("the publishers list allows the host");
        (host, install)
    });

    assert_eq!(
        results,
        hosts.map(|host| (host, Err("Member.ApiHost".to_owned())))
    );
}

#[test]
fn limits_of_a_host_name() {
    let label = "a".repeat(63);
    let refused = Err("Member.ApiHost".to_owned());
    // Three labels of 63 characters and their dots are 192 characters.
    let cases = [
        (
            "253 characters",
            format!("{label}.{label}.{label}.{}", "a".repeat(61)),
            Ok(()),
        ),
        (
            "254 characters",
            format!("{label}.{label}.{label}.{}", "a".repeat(62)),
            refused.clone(),
        ),
        (
            "a label of 64 characters",
            format!("{label}a.example.org"),
            refused,
        ),
    ];

    let results = cases.each_ref().map(|(case, host, _)| {
        let install = installed_naming(host).expect("the publishers list allows the host");
        (*case, install)
    });

    assert_eq!(results, cases.map(|(case, _, expected)| (case, expected)));
}

#[test]
fn internationalised_host_name_is_accepted_in_its_ascii_form() {
    let install =
        installed_naming("xn--caf-dma.example.org").expect("the publishers list allows the host");

    assert_eq!(install, Ok(()));
}
