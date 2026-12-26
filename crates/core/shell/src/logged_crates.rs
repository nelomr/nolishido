// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whose records the log takes: those of the `nolishido` crates and of the crate of the app.

const CORE_CRATE: &str = "nolishido";

/// Whether the log takes a record with this target. The crate of a record is its target up to the
/// first `::`. It is taken when that crate is `nolishido` or `app_crate`, or one of these followed
/// by `_`, as `my_app_lib` is for `my-app`. All others are left out, known or not.
///
/// A `-` is read as `_` in `app_crate` alone, since the path of a module has none.
pub(crate) fn is_logged(target: &str, app_crate: Option<&str>) -> bool {
    let record_crate = target.split_once("::").map_or(target, |(name, _)| name);
    is_named_after(record_crate, CORE_CRATE)
        || app_crate.is_some_and(|name| is_named_after(record_crate, &name.replace('-', "_")))
}

/// Whether the name of the crate is `name`, alone or followed by `_`.
fn is_named_after(record_crate: &str, name: &str) -> bool {
    record_crate
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
}
