// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release manifest publication time and notes", its parse-stage scenarios.

use nolishido_updater::ReleaseManifest;
use serde_json::Value;

use crate::release_manifest_payload::{bytes, manifest, manifest_with, not_refused_as_malformed};

#[test]
fn release_manifest_without_notes_is_accepted() {
    let mut without_notes = manifest();
    without_notes.remove("notes");

    let read = ReleaseManifest::parse(&bytes(without_notes))
        .expect("a release manifest without notes is accepted");

    assert_eq!(read.notes(), None);
}

#[test]
fn release_manifest_with_null_notes_is_refused() {
    let not_refused = not_refused_as_malformed(vec![(
        "notes null",
        bytes(manifest_with("notes", Value::Null)),
    )]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed, got {not_refused:?}"
    );
}

#[test]
fn release_manifest_without_a_publication_time_is_refused() {
    let mut without_published_at = manifest();
    without_published_at.remove("published_at");

    let not_refused =
        not_refused_as_malformed(vec![("published_at absent", bytes(without_published_at))]);

    assert!(
        not_refused.is_empty(),
        "expected ManifestMalformed, got {not_refused:?}"
    );
}
