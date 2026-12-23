// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::byte_list::holds_key_bytes;
use super::clean_copy::clean_copy;
use super::direction_control::holds_direction_control;
use super::private_key_opening::opens_a_private_key;
use super::{AdmittedText, SecretDetector, TextRefusal};

/// The most characters of a text.
const LONGEST_TEXT: usize = 2_000;

/// The guard of the texts that a person writes: it refuses those that are too long, hold a secret, or hold
/// a character that may turn their direction, before anything else reads them.
///
/// With no detector it knows two general forms of a private key, anywhere in a text:
///
/// - a list of bytes, as tools print a private key: exactly 32 or 64 whole numbers from -128 to 255,
///   separated by commas or white space, each with or without its index and a colon before it. It opens with
///   a square bracket, a brace or a parenthesis, and may be cut before the one that closes it
///   when no words follow;
/// - the opening of a private key in PEM form, of any algorithm, or in that of PGP: `-----BEGIN` and a
///   label on the same line that holds `PRIVATE` and, after it, `KEY`, with or without the dashes that close
///   the line.
///
/// A build adds a [`SecretDetector`] for each other kind of secret it can recognise.
///
/// ```
/// use nolishido_engine::{InputGuard, SecretDetector};
///
/// let guard = InputGuard::new(vec![SecretDetector::new("library-card", |text| {
///     text.contains("card-pin-")
/// })]);
///
/// match guard.admit("Where is \"Dune\"?") {
///     Ok(question) => println!("{} bytes to read", question.as_str().len()),
///     Err(refusal) => println!("{refusal}"),
/// }
/// ```
pub struct InputGuard {
    detectors: Vec<SecretDetector>,
}

impl InputGuard {
    /// A guard that searches for the general forms and with each of `detectors`.
    #[must_use]
    pub fn new(detectors: Vec<SecretDetector>) -> Self {
        Self { detectors }
    }

    /// The module ids of the detectors this guard searches with.
    pub fn module_ids(&self) -> impl Iterator<Item = &str> {
        self.detectors.iter().map(SecretDetector::module_id)
    }

    /// Admits `text`, unchanged, for others to read.
    ///
    /// The text is searched as it was written and, when it holds control characters or others that
    /// show nothing, white space apart, also in a copy without them.
    ///
    /// # Errors
    ///
    /// [`TextRefusal::TooLong`] when `text` has over 2,000 characters, before anything searches it;
    /// [`TextRefusal::Secret`] when it holds a private key of a general form, or a detector finds a secret
    /// in it; [`TextRefusal::DirectionControl`] when it holds neither, and has a character that may turn
    /// the direction of the text.
    pub fn admit<'t>(&self, text: &'t str) -> Result<AdmittedText<'t>, TextRefusal> {
        if text.chars().nth(LONGEST_TEXT).is_some() {
            return Err(TextRefusal::TooLong);
        }
        let clean = clean_copy(text);
        let holds_a_secret = std::iter::once(text)
            .chain(clean.as_deref())
            .any(|searched| self.finds_secret_in(searched));
        if holds_a_secret {
            return Err(TextRefusal::Secret);
        }
        if holds_direction_control(text) {
            return Err(TextRefusal::DirectionControl);
        }
        Ok(AdmittedText::new(text))
    }

    fn finds_secret_in(&self, text: &str) -> bool {
        holds_key_bytes(text)
            || opens_a_private_key(text)
            || self
                .detectors
                .iter()
                .any(|detector| detector.finds_secret_in(text))
    }
}
