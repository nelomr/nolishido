---
default: minor
---

# Tell which pack a plan is from, and which replies need their body

`nolishido-pack` and `nolishido-engine` tell a program that sends the request of a plan what it has to know.

- `VerifiedPack::is_same_as` says whether two loaded packs came from the same signed bytes. The same content signed
  again is another pack.
- `Plan::is_from` says whether a plan was made from a loaded pack, so a plan that waited can be made again after an
  update.
- `HttpReply::needs_body` says, from the status and the type, whether the body of a reply is read, and
  `HttpReply::with_body` adds it later.
- `NoReply::BodyTooLong` ends a run whose reply had a body over the limit, as `Run.TooLarge`.
