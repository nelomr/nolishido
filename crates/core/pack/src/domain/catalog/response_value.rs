// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

/// A value of a response, by its JSON type.
pub(crate) enum ResponseValue {
    Null,
    Flag(bool),
    Number(ResponseNumber),
    Text(String),
    List(Vec<ResponseValue>),
    Object(BTreeMap<String, ResponseValue>),
}

/// A number of a response: an integer that fits 64 bits is kept exact, any other is a double.
pub(crate) enum ResponseNumber {
    Unsigned(u64),
    Signed(i64),
    Double(f64),
}
