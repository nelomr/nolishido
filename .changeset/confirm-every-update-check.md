---
default: major
---

# Limit downloads and confirm every update check

The updater takes up to 1 MiB and 30 seconds for each release document, and for an artifact up to its
signed size, one hour, and 30 seconds without a byte. It follows no redirect.

Every check verifies the release manifest and its timestamp, also when there is no newer version. A failed
check is repeated after an hour, and a random part is added to each wait. A check is confirmed when they
verify and, for a newer version with a target for the platform, the offer matches the manifest. The
updater keeps in `update-record.json`, in the app data directory, the time of the last confirmed check, or
of the start of the count before the first one, and the newest release manifest it has verified. A release
older than that one, while the current `release` keys verify it, or than the running version, is refused.
When no check has been confirmed for 14 days and two in a row have failed, the app tells the user. It also
tells when an accepted update could not be installed.

Root metadata has up to 1 MiB; a publishers list or a registry index up to 8 MiB, and its signatures are
checked before its content is read. A longer one has an `Oversized.` code. Versions seen count per signing
key: the floor is the version that a threshold of the current keys has reached. With no recorded
publisher, a pack seen before is accepted only at the highest version seen, reached by the current keys of
its publisher.

Breaking: `VersionedItem::Metadata` has the member `key` and `VersionedItem` has the variant `SignedPack`:
a store of seen versions keeps one version for each of them; `verify_release` returns a `VerifiedRelease`,
whose `into_update` gives the update or `NotNewer` or `TargetMissing`, and a release older than the
running version is `UpdaterError::Rollback`; `ReleaseCheck` has `kept_manifest` and no `offered_version`
or `offered_url`; `UpdatePrompt` has the methods `warn_unconfirmed` and `warn_not_installed`.
`verify_release` does not look at what the plugin offers, so a caller compares the url and the version
offered with those of the `VerifiedUpdate`. The url of an artifact must answer with the artifact itself,
not with a redirect, and the headers and client options set on the updater plugin do not apply to these
requests.
