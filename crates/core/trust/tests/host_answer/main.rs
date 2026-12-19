// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Native half of the pack-authoring scenarios "Failing host is refused" and "Failing host digest is
//! refused" (G99, G100, G105): the cfg-free mapping from what the injected host answered to the
//! result of a port, through the public `host_signature_is_valid` and `host_digest`.

mod failing_host;
mod failing_host_digest;
