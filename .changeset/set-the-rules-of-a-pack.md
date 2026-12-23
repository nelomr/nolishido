---
default: major
---

# Set the rules of a pack

Every member of a pack manifest has a rule. Ids and asset names are lower-case names of up to 64
characters. The version goes from 1 to 9007199254740991. A pack names exactly one API host, a lower-case
DNS host name. The name of a pack has up to 100 characters and its legal text up to 20,000, each with a
letter or digit, both in the languages of its catalog. Assets are PNG, JPEG, WebP or SVG images. A
manifest holds up to 200,000 JSON values besides those of its catalog. A breach has a `Member.` code or
`Oversized.Values`.

An envelope has one signature per key and algorithm. `signPack`, `signEnvelope` and `assembleEnvelope` of
`@nolishido/pack-sdk` throw a `TypeError` when a signature is repeated.

`PublisherId` of `nolishido-trust` gives its text with `as_str`.

Breaking: `validatePack` refuses a pack that does not follow these rules, and `nolishido-trust` and
`nolishido-updater` refuse an envelope with a repeated signature.
