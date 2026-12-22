// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Update record kept between runs", an update record whose time is after the current one,
//! and the release manifest that a check failed by its offer leaves as a floor for the next one.

use serde_json::{Value, json};

use super::ANOTHER_URL;
use super::running_app::{
    RunningApp, ServedFiles, TEN_DAYS_AGO, Unreachable, record_of_ten_days_ago, update_at,
};
use crate::adapters::tauri_glue::recorded_warnings::warnings_of;
use crate::adapters::tauri_glue::signed_release::{NOW, SignedRelease, TARGET_URL};
use crate::adapters::tauri_glue::update_check_error::UpdateCheckError;
use crate::domain::UpdaterError;

/// The release manifest envelope of `release`.
fn manifest_of(release: &SignedRelease) -> Value {
    release.response["release_manifest"].clone()
}

/// Whether one of `warnings` names the update record.
fn name_the_record(warnings: &[String]) -> bool {
    warnings
        .iter()
        .any(|warning| warning.contains("update record"))
}

#[test]
fn confirmed_check_is_kept_for_the_next_run() {
    let release = SignedRelease::of("0.5.0");
    let mut app =
        RunningApp::started_with_record(&record_of_ten_days_ago(&SignedRelease::of("0.4.0")));

    app.check(&ServedFiles::of(&release), Ok(None))
        .result
        .expect("the check is confirmed");

    assert_eq!(
        app.restarted().record(),
        Some((NOW, Some(manifest_of(&release)))),
        "the next start must read the time of the confirmed check and its release manifest"
    );
}

#[test]
fn first_check_begins_the_count() {
    let mut app = RunningApp::started();

    let checked = app.check(&Unreachable, Ok(None));
    let written = app
        .record_file()
        .and_then(|file| serde_json::from_str::<Value>(&file).ok());

    assert!(
        matches!(
            checked.result,
            Err(UpdateCheckError::Refused(UpdaterError::ReleaseUnavailable))
        ),
        "a release location that does not answer must fail the check, got {:?}",
        checked.result
    );
    assert_eq!(
        written,
        Some(json!({ "confirmed_at": NOW })),
        "the first check must write its time as the start of the count, and no release manifest"
    );
}

#[test]
fn failed_check_does_not_move_the_count() {
    let kept = SignedRelease::of("0.5.0");
    let file = record_of_ten_days_ago(&kept);
    let mut app = RunningApp::started_with_record(&file);

    let checked = app.check(&Unreachable, Ok(None));

    assert!(
        checked.result.is_err(),
        "a release location that does not answer must fail the check, got {:?}",
        checked.result
    );
    assert_eq!(
        (app.record(), app.record_file()),
        (
            Some((TEN_DAYS_AGO, Some(manifest_of(&kept)))),
            Some(file.clone())
        ),
        "a failed check must leave the update record as it was, in memory and in its file"
    );
}

#[test]
fn time_in_the_future_does_not_change_the_record() {
    let later = NOW + 30 * 86_400;
    let file = json!({ "confirmed_at": later }).to_string();
    let mut app = RunningApp::started_with_record(&file);

    app.check(&Unreachable, Ok(None))
        .result
        .expect_err("the check fails");

    assert_eq!(
        (app.record(), app.record_file()),
        (Some((later, None)), Some(file)),
        "a failed check must leave an update record of a later time as it was"
    );
}

#[test]
fn malformed_update_record_is_ignored() {
    let time = TEN_DAYS_AGO;
    let manifest = manifest_of(&SignedRelease::of("0.5.0"));
    let malformed = [
        ("empty", String::new()),
        ("not JSON", "<html>".to_owned()),
        ("array", format!("[{time},{manifest}]")),
        ("no time", format!(r#"{{"release_manifest":{manifest}}}"#)),
        ("time null", r#"{"confirmed_at":null}"#.to_owned()),
        ("time as text", format!(r#"{{"confirmed_at":"{time}"}}"#)),
        (
            "unknown member",
            format!(r#"{{"confirmed_at":{time},"checked_at":{time}}}"#),
        ),
        (
            "time twice",
            format!(r#"{{"confirmed_at":{time},"confirmed_at":{time}}}"#),
        ),
        (
            "manifest twice",
            format!(
                r#"{{"confirmed_at":{time},"release_manifest":{manifest},"release_manifest":{manifest}}}"#
            ),
        ),
        (
            "manifest null",
            format!(r#"{{"confirmed_at":{time},"release_manifest":null}}"#),
        ),
        (
            "manifest as text",
            format!(r#"{{"confirmed_at":{time},"release_manifest":"{{}}"}}"#),
        ),
    ];

    let not_ignored: Vec<_> = malformed
        .into_iter()
        .map(|(form, file)| {
            let mut records = Vec::new();
            let warnings = warnings_of(|| {
                let mut app = RunningApp::started_with_record(&file);
                app.check(&Unreachable, Ok(None));
                records = vec![app.record(), app.restarted().record()];
            });
            (form, records, warnings)
        })
        .filter(|(_, records, warnings)| {
            *records != [Some((NOW, None)), Some((NOW, None))] || !name_the_record(warnings)
        })
        .collect();

    assert!(
        not_ignored.is_empty(),
        "expected each form ignored as a whole with a warning, and the count begun at the first \
         check, in memory and at the next start, got {not_ignored:?}"
    );
}

#[test]
fn unreadable_update_record_is_not_overwritten_by_a_failed_check() {
    let file = record_of_ten_days_ago(&SignedRelease::of("0.5.0"));
    let mut started = None;
    let warnings = warnings_of(|| started = Some(RunningApp::started_with_unreadable_record()));
    let mut app = started.expect("the app starts");
    app.make_record_readable(&file);

    let checked = app.check(&Unreachable, Ok(None));

    assert!(
        checked.result.is_err(),
        "a release location that does not answer must fail the check, got {:?}",
        checked.result
    );
    assert!(
        name_the_record(&warnings),
        "an update record that cannot be read must leave a warning, got {warnings:?}"
    );
    assert_eq!(
        app.record(),
        Some((NOW, None)),
        "the count must begin at the first check when the update record could not be read"
    );
    assert_eq!(
        app.record_file(),
        Some(file),
        "a failed check must not write over an update record that could not be read"
    );
}

#[test]
fn unreadable_update_record_is_written_again_by_a_confirmed_check() {
    let release = SignedRelease::of("0.5.0");
    let mut app = RunningApp::started_with_unreadable_record();
    app.make_record_readable(&record_of_ten_days_ago(&SignedRelease::of("0.4.0")));

    app.check(&ServedFiles::of(&release), Ok(None))
        .result
        .expect("the check is confirmed");
    let written = app
        .record_file()
        .and_then(|file| serde_json::from_str::<Value>(&file).ok());

    assert_eq!(
        written,
        Some(json!({ "confirmed_at": NOW, "release_manifest": manifest_of(&release) })),
        "a confirmed check must write its time and its release manifest over an update record that \
         could not be read at the start"
    );
}

#[test]
fn update_record_that_cannot_be_written_changes_nothing_else() {
    let release = SignedRelease::of("0.6.0");
    let mut app =
        RunningApp::started_with_record(&record_of_ten_days_ago(&SignedRelease::of("0.5.0")));
    app.make_record_unwritable();
    let mut offered = None;

    let warnings = warnings_of(|| {
        offered = app
            .check(
                &ServedFiles::of(&release),
                Ok(Some(update_at(TARGET_URL, "0.6.0"))),
            )
            .result
            .expect("the check is confirmed")
            .map(|(update, ())| update.version().to_string());
    });

    assert_eq!(
        offered.as_deref(),
        Some("0.6.0"),
        "the update must be offered when the update record cannot be written"
    );
    assert!(
        name_the_record(&warnings),
        "an update record that cannot be written must leave a warning, got {warnings:?}"
    );
    assert_eq!(
        app.record(),
        Some((NOW, Some(manifest_of(&release)))),
        "the time and the manifest of the check must count until the app closes"
    );
    assert_eq!(
        app.restarted().record().map(|(time, _)| time),
        Some(TEN_DAYS_AGO),
        "the next start must read the update record that could not be replaced"
    );
}

#[test]
fn manifest_of_a_check_failed_by_its_offer_is_a_floor() {
    let mut app =
        RunningApp::started_with_record(&record_of_ten_days_ago(&SignedRelease::of("0.4.0")));
    app.version = "0.4.0";
    app.check(
        &ServedFiles::of(&SignedRelease::of("0.6.0")),
        Ok(Some(update_at(ANOTHER_URL, "0.6.0"))),
    )
    .result
    .expect_err("the check fails because of its offer");
    let mut app = app.restarted();
    app.version = "0.4.0";
    let time_kept = app.record().map(|(time, _)| time);

    let next = app.check(
        &ServedFiles::of(&SignedRelease::of("0.5.0")),
        Ok(Some(update_at(TARGET_URL, "0.5.0"))),
    );

    assert!(
        matches!(
            next.result,
            Err(UpdateCheckError::Refused(UpdaterError::Rollback))
        ),
        "expected Rollback, got {:?}",
        next.result
    );
    assert_eq!(
        time_kept,
        Some(TEN_DAYS_AGO),
        "the file must keep the time of the last confirmed check with the new manifest"
    );
}
