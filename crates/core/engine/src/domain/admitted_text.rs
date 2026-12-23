// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A text that an [`InputGuard`](crate::InputGuard) admitted, as it was written.
///
/// Whatever reads a text of a person takes it as this type, so it cannot be given one that no guard
/// judged. Its `Debug` does not show the text. That a text was admitted does not mean that it holds no
/// secret: a guard finds only the forms it knows.
///
/// ```
/// use nolishido_engine::AdmittedText;
///
/// fn words(question: &AdmittedText<'_>) -> usize {
///     question.as_str().split_whitespace().count()
/// }
/// ```
///
/// Only a guard makes one, so this does not compile:
///
/// ```compile_fail,E0423
/// use nolishido_engine::AdmittedText;
///
/// let unjudged = AdmittedText("Where is Dune?");
/// ```
pub struct AdmittedText<'t>(&'t str);

impl<'t> AdmittedText<'t> {
    pub(super) fn new(text: &'t str) -> Self {
        Self(text)
    }

    /// The text, exactly as it was written.
    #[must_use]
    pub fn as_str(&self) -> &'t str {
        self.0
    }
}

impl std::fmt::Debug for AdmittedText<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AdmittedText")
            .finish_non_exhaustive()
    }
}
