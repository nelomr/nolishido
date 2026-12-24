// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! HTTPS client facade: rules that cannot be turned off, for a host named by the build and for one
//! named by data.

mod client_rules;
mod fixed_host_client;
mod given_host_client;
#[cfg(test)]
mod loopback_server;
mod payment_header;
mod public_address;
mod public_lookup;
mod reply;
mod request;
mod request_error;
mod request_thread;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub use fixed_host_client::FixedHostClient;
pub use given_host_client::GivenHostClient;
pub use reply::Reply;
pub use request::Request;
pub use request_error::RequestError;
