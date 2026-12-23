// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Required modules must be built in": every module the pack's Required modules
//! section names must be, by exact id, one of the built-in modules the caller passes to install and to
//! load. A load judges them last. The valid chain's install and the load of a recorded pack have only the
//! sample module built in.

use nolishido_pack::{PackError, verify_pack};
use nolishido_trust::AwsLcSha256;
use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::recorded_pack::{PackRecord, listed_publisher_keys, load, load_request, sample_record};
use crate::signed_envelope::with_fake_algorithms;
use crate::valid_chain::ValidChain;

/// A module that is not built in where only the sample module is.
const OTHER_MODULE: &str = "other-module";

#[test]
fn pack_requiring_a_missing_module_is_refused() {
    // The valid chain's install has only the sample module built in.
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("required_modules".to_owned(), json!(["missing-module"]));
    })
    .expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(result, Err(PackError::ModuleNotBuiltIn)),
        "expected ModuleNotBuiltIn, got {result:?}"
    );
}

#[test]
fn installed_pack_is_refused_by_a_build_without_its_module() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("required_modules".to_owned(), json!([OTHER_MODULE]));
    })
    .expect("the sample manifest is a JSON object");
    ValidChain::listing(&envelope)
        .expect("the valid chain lists the pack")
        .install_built_with(OTHER_MODULE, &envelope)
        .expect("the build with the module installs the pack");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let result = load(&record, &envelope, &keys, &AwsLcSha256);

    assert!(
        matches!(result, Err(PackError::ModuleNotBuiltIn)),
        "expected ModuleNotBuiltIn, got {result:?}"
    );
}

#[test]
fn load_given_no_modules_is_refused() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");
    let request = load_request(&record, &envelope, &keys);

    let result = with_fake_algorithms(|algorithms| verify_pack(&request, &AwsLcSha256, algorithms));

    assert!(
        matches!(result, Err(PackError::ModuleNotBuiltIn)),
        "expected ModuleNotBuiltIn, got {result:?}"
    );
}

#[test]
fn installed_pack_with_its_module_loads() {
    // The sample pack requires the sample module and no other.
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let result = load(&record, &envelope, &keys, &AwsLcSha256);

    assert!(result.is_ok(), "expected the pack to load, got {result:?}");
}

#[test]
fn earlier_fault_wins_over_a_missing_module() {
    let empty_catalog = signed_sample_pack_with(|manifest| {
        manifest.insert("catalog".to_owned(), json!({}));
        manifest.insert("required_modules".to_owned(), json!([OTHER_MODULE]));
    })
    .expect("the sample manifest is a JSON object");
    let sample_catalog = signed_sample_pack_with(|manifest| {
        manifest.insert("required_modules".to_owned(), json!([OTHER_MODULE]));
    })
    .expect("the sample manifest is a JSON object");
    let own_record =
        sample_record(&empty_catalog).expect("the SHA-256 of the envelope is available");
    let record_of_another_version = PackRecord {
        version: 2,
        ..sample_record(&sample_catalog).expect("the SHA-256 of the envelope is available")
    };
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let refused_catalog = load(&own_record, &empty_catalog, &keys, &AwsLcSha256);
    let other_version = load(
        &record_of_another_version,
        &sample_catalog,
        &keys,
        &AwsLcSha256,
    );

    assert_eq!(
        [refused_catalog, other_version]
            .map(|result| result.map(|_| ()).map_err(|error| error.code())),
        [
            Err("Catalog.Shape".to_owned()),
            Err("EntryMismatch.Version".to_owned()),
        ]
    );
}
