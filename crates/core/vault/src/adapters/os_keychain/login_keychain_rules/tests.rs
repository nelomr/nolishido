// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What each code of the macOS keychain means, and the names that are refused, with no call to the system.

use super::{check_names, failed_add, failed_find};
use crate::domain::KeychainError;

const NOT_FOUND: i32 = -25300;

const DUPLICATE: i32 = -25299;

/// Failures that say neither that there is no item nor that there is one: another build of the app, a
/// person who says no, and a damaged item.
const OTHER_FAILURES: [i32; 3] = [-25293, -128, -25304];

#[test]
fn only_not_found_says_that_there_is_no_item() {
    let not_found = failed_find::<()>(NOT_FOUND);
    assert!(
        matches!(not_found, Ok(None)),
        "a find with {NOT_FOUND} must say that there is no item, got {not_found:?}"
    );
    for code in OTHER_FAILURES.into_iter().chain([DUPLICATE]) {
        let found = failed_find::<()>(code);
        assert!(
            matches!(found, Err(KeychainError::Unavailable)),
            "a find with {code} must be the error of the keychain, got {found:?}"
        );
    }
}

#[test]
fn only_a_duplicate_says_that_the_item_exists() {
    let duplicate = failed_add(DUPLICATE);
    assert!(
        matches!(duplicate, KeychainError::ItemExists),
        "an add with {DUPLICATE} must say that the item exists, got {duplicate:?}"
    );
    for code in OTHER_FAILURES.into_iter().chain([NOT_FOUND]) {
        let failure = failed_add(code);
        assert!(
            matches!(failure, KeychainError::Unavailable),
            "an add with {code} must be the error of the keychain, got {failure:?}"
        );
    }
}

#[test]
fn an_empty_name_is_refused() {
    for (service, account) in [("", "master-key.app"), ("com.example.notes", "")] {
        let checked = check_names(service, account);
        assert!(
            matches!(checked, Err(KeychainError::Unavailable)),
            "the service {service:?} with the account {account:?} must be refused, got {checked:?}"
        );
    }
    let checked = check_names("com.example.notes", "master-key.app");
    assert!(
        checked.is_ok(),
        "a service and an account must be taken, got {checked:?}"
    );
}
