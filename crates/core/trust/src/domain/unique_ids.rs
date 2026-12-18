// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashMap;
use std::hash::Hash;

use super::{MalformedReason, TrustError};

/// `items` keyed by the `id` each holds, every id listed once.
///
/// # Errors
///
/// [`TrustError::Malformed`] with [`MalformedReason::Shape`] when two items hold the same id.
pub(crate) fn by_unique_id<K: Clone + Eq + Hash, V>(
    items: Vec<V>,
    id: impl Fn(&V) -> &K,
) -> Result<HashMap<K, V>, TrustError> {
    let mut by_id = HashMap::with_capacity(items.len());
    for item in items {
        if by_id.insert(id(&item).clone(), item).is_some() {
            return Err(TrustError::Malformed(MalformedReason::Shape));
        }
    }
    Ok(by_id)
}
