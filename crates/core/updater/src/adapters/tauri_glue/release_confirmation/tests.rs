// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One check of an app: the offer against the release, a release that is no update, and the root
//! chain walk. What a check keeps for the next one and for the next start is apart.

mod running_app;
mod update_record_kept_between_runs;

use super::super::root_versions::root_versions;
use super::super::signed_release::{SignedRelease, TARGET, TARGET_URL};
use super::super::started_trust::trusted_version;
use super::super::update_check_error::UpdateCheckError;
use crate::domain::UpdaterError;
use running_app::{RunningApp, ServedFiles, TEN_DAYS_AGO, record_of_ten_days_ago, update_at};

/// A well-formed url other than the target's.
const ANOTHER_URL: &str = "https://releases.example.test/app/another.app.tar.gz";

#[test]
fn offer_that_differs_from_the_manifest_fails_the_check() {
    let running = SignedRelease::of("0.5.0");
    let release = SignedRelease::of("0.6.0");
    let source = ServedFiles::of(&release);
    let offers = [
        ("another url", Some(update_at(ANOTHER_URL, "0.6.0"))),
        ("another version", Some(update_at(TARGET_URL, "0.7.0"))),
        ("no newer version", None),
    ];

    let checks = offers.map(|(offer, selected)| {
        let mut app = RunningApp::started_with_record(&record_of_ten_days_ago(&running));
        let checked = app.check(&source, Ok(selected));
        (offer, checked, app.record().map(|(time, _)| time))
    });

    let not_failed: Vec<_> = checks
        .iter()
        .map(|(offer, checked, _)| (*offer, &checked.result))
        .filter(|answer| {
            !matches!(
                answer,
                (
                    "another url",
                    Err(UpdateCheckError::Refused(UpdaterError::UrlMismatch))
                ) | (
                    "another version" | "no newer version",
                    Err(UpdateCheckError::Refused(UpdaterError::VersionMismatch))
                )
            )
        })
        .collect();
    assert!(
        not_failed.is_empty(),
        "expected UrlMismatch for another url and VersionMismatch for the others, got {not_failed:?}"
    );
    assert!(
        checks
            .iter()
            .all(|(_, checked, _)| checked.given == [release.response.clone()]),
        "the plugin must select from the update response as it was served"
    );
    assert_eq!(
        checks.map(|(_, _, time)| time),
        [Some(TEN_DAYS_AGO); 3],
        "a check failed by its offer must not move the time of the last confirmed check"
    );
}

#[test]
fn offer_that_the_plugin_cannot_read_fails_the_check() {
    let mut app =
        RunningApp::started_with_record(&record_of_ten_days_ago(&SignedRelease::of("0.5.0")));
    let source = ServedFiles::of(&SignedRelease::of("0.6.0"));
    let no_entry = tauri_plugin_updater::Error::TargetsNotFound(vec![TARGET.to_owned()]);

    let checked = app.check(&source, Err(no_entry.into()));

    assert!(
        matches!(
            checked.result,
            Err(UpdateCheckError::Plugin(
                tauri_plugin_updater::Error::TargetsNotFound(_)
            ))
        ),
        "expected the error of the plugin, got {:?}",
        checked.result
    );
    assert_eq!(
        app.record().map(|(time, _)| time),
        Some(TEN_DAYS_AGO),
        "a check failed by its offer must not move the time of the last confirmed check"
    );
}

#[test]
fn release_that_is_not_newer_is_confirmed_whatever_the_offer_says() {
    let source = ServedFiles::of(&SignedRelease::of("0.5.0"));

    let checked = RunningApp::started().check(&source, Ok(Some(update_at(ANOTHER_URL, "0.6.0"))));

    assert!(
        matches!(checked.result, Ok(None)),
        "expected a confirmed check and no update, got {:?}",
        checked.result
    );
}

#[test]
fn release_without_a_target_for_the_platform_confirms_the_check() {
    let source = ServedFiles::of(&SignedRelease::of("0.6.0"));

    let mut app = RunningApp::started();
    app.target = "windows-x86_64";

    let checked = app.check(&source, Ok(Some(update_at(TARGET_URL, "0.6.0"))));

    assert!(
        matches!(checked.result, Ok(None)),
        "expected a confirmed check and no update, got {:?}",
        checked.result
    );
}

#[test]
fn rotation_is_followed_when_the_release_is_not_newer() {
    let source = ServedFiles::of(&SignedRelease::of("0.5.0")).with_root_two();
    let mut app = RunningApp::started();

    app.check(&source, Ok(None));

    assert_eq!(
        trusted_version(&app.trust),
        2,
        "the served root version must be trusted when there is no newer release"
    );
}

#[test]
fn rotation_is_followed_when_the_update_response_fails() {
    let source = ServedFiles::none().with_root_two();
    let mut app = RunningApp::started();

    let checked = app.check(&source, Ok(None));

    assert!(
        matches!(
            checked.result,
            Err(UpdateCheckError::Refused(UpdaterError::ReleaseUnavailable))
        ),
        "an update response that is not found must fail the check, got {:?}",
        checked.result
    );
    assert_eq!(
        trusted_version(&app.trust),
        2,
        "the served root version must be trusted when the update response fails"
    );
}

#[test]
fn rotation_of_an_update_check_is_in_force() {
    let source = ServedFiles::none().with_root_two();
    let mut app = RunningApp::started();

    app.check(&source, Ok(None));

    assert_eq!(
        root_versions(&app.trust.published.current()),
        (2, vec![1]),
        "the root version a check rotated to must be in force, with the one it replaced before it"
    );
}
