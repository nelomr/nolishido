// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why a text was refused. It says only the reason: it holds nothing of the text, nor where the secret is
/// or which detector found it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
#[non_exhaustive]
pub enum TextRefusal {
    /// The text has over 2,000 characters. It was not searched.
    #[error("text refused: too long")]
    TooLong,
    /// The text holds what looks like a secret.
    #[error("text refused: it holds a secret")]
    Secret,
    /// The text holds a character that may change the direction of what is shown (`Bidi_Control` of Unicode),
    /// so a person may see it in another order than a program reads it. It holds no secret that the guard
    /// knows.
    #[error("text refused: an invisible character in it may change the order in which it is shown")]
    DirectionControl,
}
