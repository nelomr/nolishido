---
default: patch
---

# Refuse null in place of an optional member

An explicit `null` is now refused as malformed in place of an optional member of root metadata (`registry_url` and the roles
`publishers`, `registry`, `release`, `licence` and `timestamp`) and of a pack manifest section (`identity`, `catalog`, `api`,
`disclaimer`, `theme`, `companion`, `blocks`, `entity_kinds`, `onboarding`, `required_modules` and `assets`). This affects
`nolishido-trust` and the verifier of `@nolishido/pack-sdk`, where a required section given as `null` is now `Malformed.Shape`
instead of `MissingSection`.
