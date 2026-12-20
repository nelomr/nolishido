// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use nolishido_vault::KeychainError;

/// Why the harness refused to start or its keychain probe failed.
#[derive(Debug)]
pub(super) enum HarnessError {
    /// The process does not run on a GitHub-hosted runner.
    NotGithubHostedRunner,
    /// Another TLS provider is already the process default.
    CryptoProviderTaken,
    /// The environment variable is not set or is not Unicode.
    MissingInput(&'static str),
    /// The test root file cannot be read.
    RootUnreadable,
    /// The release url is not a release location.
    InvalidReleaseLocation,
    /// The OS keychain could not be read or written.
    Keychain(KeychainError),
    /// The probe item holds other bytes than the probe writes.
    ProbeItemMismatch,
}

impl fmt::Display for HarnessError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotGithubHostedRunner => formatter.write_str(
                "the updater harness runs only on GitHub-hosted runners, never on a local machine",
            ),
            Self::CryptoProviderTaken => {
                formatter.write_str("another TLS provider is already the process default")
            }
            Self::MissingInput(name) => write!(formatter, "`{name}` is not set"),
            Self::RootUnreadable => formatter.write_str("the test root file cannot be read"),
            Self::InvalidReleaseLocation => {
                formatter.write_str("the release url is not a release location")
            }
            Self::Keychain(error) => write!(formatter, "keychain probe: {error}"),
            Self::ProbeItemMismatch => {
                formatter.write_str("keychain probe: the item holds other bytes")
            }
        }
    }
}

impl std::error::Error for HarnessError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Keychain(error) => Some(error),
            _ => None,
        }
    }
}

impl From<KeychainError> for HarnessError {
    fn from(error: KeychainError) -> Self {
        Self::Keychain(error)
    }
}
