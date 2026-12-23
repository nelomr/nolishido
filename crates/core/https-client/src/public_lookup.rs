// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The lookup of a name that comes in data: one for each request, and refused when any of its
//! addresses is not public.

use std::io;
use std::net::SocketAddr;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use tokio::net::lookup_host;

use crate::RequestError;
use crate::public_address::is_public;

#[cfg(test)]
mod tests;

/// A resolver that gives the addresses of one answer of `lookup`, and only when all are public.
pub(crate) struct PublicLookup<L> {
    lookup: L,
}

impl<L> PublicLookup<L> {
    /// The resolver that asks `lookup` for the addresses of a name.
    pub(crate) fn new(lookup: L) -> Self {
        Self { lookup }
    }
}

impl<L, F> Resolve for PublicLookup<L>
where
    L: Fn(String) -> F + Send + Sync + 'static,
    F: Future<Output = io::Result<Vec<SocketAddr>>> + Send + 'static,
{
    fn resolve(&self, name: Name) -> Resolving {
        let answer = (self.lookup)(name.as_str().to_owned());
        Box::pin(async move {
            let addresses = answer.await?;
            if addresses.iter().all(|address| is_public(address.ip())) {
                Ok(Box::new(addresses.into_iter()) as Addrs)
            } else {
                Err(RequestError::HostNotPublic.into())
            }
        })
    }
}

/// The addresses that the system gives for `name`. Their port is 0, which leaves the port to the
/// address asked.
pub(crate) async fn system_lookup(name: String) -> io::Result<Vec<SocketAddr>> {
    lookup_host((name, 0)).await.map(Iterator::collect)
}
