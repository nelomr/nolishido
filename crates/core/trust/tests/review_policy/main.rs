// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Review policy scenarios (G11), decided through the pure `review` function over plain values:
//! the kind of the trust root, the user's accepted record and the pack version's API hosts and
//! required modules. Covered: requirement "Packs of a third-party root are not reviewed by
//! Nolishido": with the third-party root switch, a first install with no accepted record, a new
//! version adding an API host, a new version adding a required module and a new version with the
//! same API hosts and required modules; with default features, a pack of the Nolishido root.

mod pack_of_the_nolishido_root;
mod pack_version;
mod packs_of_a_third_party_root;
