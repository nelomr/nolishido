// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Failed check is repeated sooner" and "User is told when updates cannot be checked":
//! what a run of checks decides, with every time given by the test.

use std::time::Duration;

use nolishido_trust::Timestamp;

use super::{CheckRun, NextCheck};

/// The current time of the checks.
const NOW: u64 = 1_800_000_000;
const DAY: u64 = 86_400;

/// What `run` gives after a check failed at [`NOW`], the last confirmed one being `seconds` before.
fn failed_after(run: &mut CheckRun, seconds: u64) -> NextCheck {
    run.after_failed(
        Some(Timestamp::new(NOW)),
        Some(Timestamp::new(NOW - seconds)),
    )
}

/// A run in which the user was told, 14 days after the last confirmed check.
fn run_that_told() -> CheckRun {
    let mut run = CheckRun::default();
    failed_after(&mut run, 14 * DAY);
    failed_after(&mut run, 14 * DAY);
    run
}

#[test]
fn check_after_a_confirmed_one_waits_a_day() {
    let mut run = CheckRun::default();
    failed_after(&mut run, DAY);

    let next = run.after_confirmed();

    assert_eq!(
        [0, 3_600, 3_601].map(|random| next.sleep(random)),
        [24, 25, 24].map(Duration::from_hours),
        "the wait after a confirmed check must go from 24 to 25 hours, both included"
    );
}

#[test]
fn check_after_a_failed_one_waits_an_hour() {
    let next = failed_after(&mut CheckRun::default(), DAY);

    assert_eq!(
        [0, 900, 901].map(|random| next.sleep(random)),
        [60, 75, 60].map(Duration::from_mins),
        "the wait after a failed check must go from 60 to 75 minutes, both included"
    );
}

#[test]
fn user_is_told_after_the_period_and_a_second_failed_check() {
    let mut run = CheckRun::default();
    failed_after(&mut run, 14 * DAY);

    let next = failed_after(&mut run, 14 * DAY);

    assert_eq!(
        next.notice,
        Some(14),
        "the second failed check in a row must tell the 14 days without a confirmed one"
    );
}

#[test]
fn first_failed_check_of_a_run_tells_nothing() {
    let next = failed_after(&mut CheckRun::default(), 30 * DAY);

    assert_eq!(
        next.notice, None,
        "the first failed check of a run must tell nothing"
    );
}

#[test]
fn period_that_is_not_over_tells_nothing() {
    let mut run = CheckRun::default();
    failed_after(&mut run, 14 * DAY - 1);

    let next = failed_after(&mut run, 14 * DAY - 1);

    assert_eq!(
        next.notice, None,
        "one second less than 14 days must tell nothing"
    );
}

#[test]
fn user_is_told_once_until_a_check_is_confirmed() {
    let mut run = run_that_told();

    let notices = [15, 16].map(|days| failed_after(&mut run, days * DAY).notice);

    assert_eq!(
        notices,
        [None, None],
        "a user already told must not be told again before a check is confirmed"
    );
}

#[test]
fn second_silence_of_a_run_is_told_too() {
    let mut run = run_that_told();
    run.after_confirmed();

    let notices = [(); 2].map(|()| failed_after(&mut run, 14 * DAY).notice);

    assert_eq!(
        notices,
        [None, Some(14)],
        "a silence after a confirmed check must be told at its second failed check"
    );
}

#[test]
fn time_in_the_future_tells_nothing() {
    let later = Timestamp::new(NOW + 30 * DAY);
    let mut run = CheckRun::default();
    run.after_failed(Some(Timestamp::new(NOW)), Some(later));

    let next = run.after_failed(Some(Timestamp::new(NOW)), Some(later));

    assert_eq!(
        next.notice, None,
        "a last confirmed check after the current time must tell nothing"
    );
}

#[test]
fn confirmed_check_starts_the_failures_again() {
    let mut run = CheckRun::default();
    failed_after(&mut run, DAY);
    run.after_confirmed();

    let next = failed_after(&mut run, 14 * DAY);

    assert_eq!(
        next.notice, None,
        "the first failed check after a confirmed one must tell nothing"
    );
}

#[test]
fn check_without_a_clock_tells_nothing() {
    let confirmed_at = Some(Timestamp::new(NOW - 14 * DAY));
    let mut run = CheckRun::default();
    failed_after(&mut run, 14 * DAY);
    let mut run_without_a_clock_first = CheckRun::default();

    let without_a_clock = run.after_failed(None, confirmed_at);
    run_without_a_clock_first.after_failed(None, confirmed_at);
    let next_with_a_clock = failed_after(&mut run_without_a_clock_first, 14 * DAY);

    assert_eq!(
        without_a_clock.notice, None,
        "a check failed without a clock must tell nothing"
    );
    assert_eq!(
        next_with_a_clock.notice,
        Some(14),
        "a check failed without a clock must count as failed for the next one"
    );
}
