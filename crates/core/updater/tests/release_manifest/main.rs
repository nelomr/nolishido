// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Release manifest scenarios on the parse stage: payload bytes read through
//! `ReleaseManifest::parse` and `TimestampDocument::parse`, strictly. Covered: the release
//! manifest format (a well-formed manifest read, an unknown member and a malformed target field
//! refused), the manifest parsed strictly (a duplicate member or target key, a target key not of the
//! form `<os>-<arch>`, empty `targets` and an empty minisign public key refused, an unknown
//! well-formed target key accepted), its publication time and notes (no notes accepted, null notes
//! and a missing publication time refused), the release version format (a pre-release suffix and
//! non-canonical forms refused, versions compared numerically, a version named as
//! `MAJOR.MINOR.PATCH`) and the timestamp format (an unknown member refused).

mod release_manifest_format;
mod release_manifest_parsed_strictly;
mod release_manifest_payload;
mod release_manifest_publication_time_and_notes;
mod release_version_format;
mod timestamp_format;
