// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Why a request gave no reply or no body, with no host, path or address in it.

/// Why a client, a reply or a body was not given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RequestError {
    /// The app has installed no process-default rustls provider, or the checks of certificates
    /// cannot start.
    #[error("TLS cannot be used: the app has installed no provider, or its checks cannot start")]
    TlsUnavailable,
    /// The host is not a plain name, or the path would change the address or make it too long.
    #[error("the host and the path make no plain https address")]
    AddressRefused,
    /// The text given for a header is empty, too long, or has a character that it may not have.
    #[error("the text given for a header cannot be sent")]
    HeaderRefused,
    /// At least one address of the host is not public.
    #[error("the host has an address that is not public")]
    HostNotPublic,
    /// The lookup, the connection, the tunnel or TLS failed, or the system gave no thread to ask with.
    #[error("no connection to the host")]
    NotConnected,
    /// The request left, or may have, and its reply did not come whole.
    #[error("no whole reply came")]
    NoReply,
    /// The body has more bytes than its reader allows.
    #[error("the body is over its limit")]
    BodyTooLong,
    /// The reply has a `Content-Encoding`, or a `Transfer-Encoding` other than `chunked`.
    #[error("the body is encoded")]
    BodyEncoded,
}

impl RequestError {
    /// Whether it is certain that nothing was sent.
    #[must_use]
    pub fn nothing_was_sent(self) -> bool {
        match self {
            Self::TlsUnavailable
            | Self::AddressRefused
            | Self::HeaderRefused
            | Self::HostNotPublic
            | Self::NotConnected => true,
            Self::NoReply | Self::BodyTooLong | Self::BodyEncoded => false,
        }
    }
}
