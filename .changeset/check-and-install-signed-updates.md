---
default: minor
---

# Check and install signed updates

Add the nolishido-updater crate: it verifies a release manifest and its timestamp against the primary
root, keeps the rotated root chain on top of the embedded root, and checks a downloaded artifact against
the manifest before it installs. The trust crate exposes `Version::get`, `lowercase_hex` and
`sha256_from_lowercase_hex` publicly.
