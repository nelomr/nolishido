---
default: minor
---

# Show the invisible characters of the release notes

The update prompt shows an invisible character of the release notes as its code, such as `\u{202e}`, and does
the same with any white space but a space, a tab or a line feed. A carriage return before a line feed is left
out. Such a character does not stop the update. `VerifiedUpdate::notes` gives that text, also to a caller of
`verify_release`; `ReleaseManifest::notes` gives it as signed. `nolishido-trust` has `is_hidden_character`,
and `nolishido-pack` gives it too.
