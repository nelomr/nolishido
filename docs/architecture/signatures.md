# Signed formats and signatures

Read when: signing or verifying a signed document, changing a signed format, or comparing these formats
with TUF or DSSE.

The signed formats follow the security model of The Update Framework (TUF), but the documents are not
TUF metadata and a TUF client cannot read them. The envelope keeps the shape of a DSSE v1 envelope and
its pre-authentication encoding, adds an `alg` member to each signature, and parses more strictly than
DSSE; the rule that a key needs both of its signatures is not part of DSSE. This page says what is
signed, what the model takes from TUF, where and why the formats differ, why every signature is a
hybrid Ed25519 + ML-DSA-65 pair, what that costs, and when the formats would become TUF-compatible.

## What is signed

Every signed document is an envelope:

```text
{"payloadType":"<media type>","payload":"<base64>","signatures":[{"alg":"<id>","keyid":"<hex>","sig":"<base64>"}]}
```

`payload` carries the exact document bytes. Each signing key adds two entries to `signatures`, one with
`alg` `ed25519` and one with `alg` `ml-dsa-65`, both under the same `keyid`.

| Document         | Payload type                                      | Signed by                   | Verified in                        |
| ---------------- | ------------------------------------------------- | --------------------------- | ---------------------------------- |
| Root metadata    | `application/vnd.nolishido.root+json`             | `root` role                 | `nolishido-trust`                  |
| Publishers list  | `application/vnd.nolishido.publishers-list+json`  | `publishers` role           | `nolishido-trust`                  |
| Registry index   | `application/vnd.nolishido.registry-index+json`   | `registry` role             | `nolishido-trust`                  |
| Pack             | `application/vnd.nolishido.pack+json`             | the publisher's listed keys | `nolishido-pack`, wasm in pack-sdk |
| Release manifest | `application/vnd.nolishido.release-manifest+json` | `release` role              | `nolishido-updater`                |
| Timestamp        | `application/vnd.nolishido.timestamp+json`        | `timestamp` role            | `nolishido-updater`                |

A `licence` role and its payload type `application/vnd.nolishido.licence+json` are reserved. Rust is
the only runtime verifier; `@nolishido/pack-sdk` signs envelopes and validates packs with the same
Rust verifier compiled to wasm.

## The model, taken from TUF

The trust model is TUF's. These rules come from the TUF specification and keep their meaning here:

- **Roles and thresholds.** Root metadata lists, per role, its keys and a threshold. A document is
  accepted when at least the threshold of distinct keys of its role signed it; a key listed twice
  counts once. A role that lists fewer distinct keys than its threshold is refused.
- **Computed key ids.** Every key id declared in metadata is recomputed from its public keys and must
  match, as TUF requires of clients.
- **Root rotation.** Root metadata N+1 is accepted only when a threshold of the `root` keys of root N
  and a threshold of its own `root` keys both signed it, and its version is exactly N+1.
- **Expiry.** Every metadata document carries `expires_at`. It is refused when the current time is at
  or after it. The clock is read once per check, so every expiry of one check is judged at the same
  time, as TUF's fixed update start time.
- **Size and order.** Root metadata has at most 1,048,576 bytes, and a publishers list or a registry
  index 8,388,608. The signatures of a list, an index, a release manifest and a timestamp are checked
  before their content is read. Of a pack, only the name of its publisher is read before, to find the
  keys, once its SHA-256 matches the registry index. Root metadata names its own keys, so its content is
  read first.
- **Anti-rollback.** The version of each accepted document is recorded per trust root and metadata
  kind, and per pack, under each key that signed it. The floor is the highest version that a threshold
  of the current keys has reached; a lower version is refused and an equal one is accepted. Replacing
  a key takes its versions out of the count. A build can also embed minimum versions, which always
  hold. The updater keeps the newest release manifest it has verified and refuses an older one, as
  long as the current `release` keys verify it; it also refuses a release older than the running one.
  A list or an index that the current keys do not accept is refused when it is acquired, whenever it
  was verified.
- **Snapshot and targets.** The registry index pins the publishers list by version and by the SHA-256
  of its exact payload bytes, and lists each pack with its version, SHA-256 and size, as TUF's
  snapshot and targets metadata do.
- **Freeze protection.** As in TUF, a separate `timestamp` role signs a small document that binds the
  current release manifest by the SHA-256 of its exact bytes and its version, and expires on its own.
  An old manifest replayed with its old timestamp is refused once that timestamp has expired. Every
  update check verifies both, also when there is no newer version, and a newer version with a target
  for the platform must be offered as the manifest says. TUF reports an expired timestamp at once; the
  app tells the user when no check has been confirmed for 14 days and two in a row have failed.
- **Revocation.** Revocation is new signed metadata that no longer lists the entry: root metadata for
  a role key, the publishers list for a publisher or a publisher key, the registry index for a pack.
  Expiry and anti-rollback stop an older document that still lists it from being served again.
- **Bound document types.** Each role signs only its own payload type, and the signature covers the
  payload type, so a signature on one kind of document cannot be presented as another. TUF reaches
  the same with the `_type` member inside its signed metadata.

## Where the formats differ from TUF and DSSE

Compared with the TUF specification 1.0 (1.0.37 at the time of writing) and DSSE v1:

| Topic                   | TUF 1.0 / DSSE v1                                                              | Here                                                                                                                                                                                                                     |
| ----------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| What is signed          | TUF: the canonical JSON form of the `signed` object                            | The DSSE v1 pre-authentication encoding of the payload type and the exact payload bytes                                                                                                                                  |
| Key id                  | TUF: SHA-256 of the canonical JSON form of the key object                      | SHA-256 of a label and both raw public keys, each prefixed with its length                                                                                                                                               |
| Public key encoding     | TUF ML-DSA (TAP 21): PEM of DER `SubjectPublicKeyInfo`                         | Raw bytes: Ed25519 32 bytes, ML-DSA-65 1952 bytes                                                                                                                                                                        |
| Base64                  | DSSE: verifiers must accept standard and URL-safe                              | Standard alphabet with padding only, decoded strictly                                                                                                                                                                    |
| Unknown members         | DSSE: ignored; TUF: preserved and included when hashing                        | Refused, at every level, as are non-object values, duplicate members and `null` in place of an optional member; the contents of pack sections with no schema yet are not checked for `null`, repeated or unknown members |
| Algorithm per entry     | DSSE: no `alg` member                                                          | `alg` on every `signatures` entry; an entry with an unknown `alg` is ignored and never counts                                                                                                                            |
| Repeated signatures     | TUF: a key id is unique in `signatures`                                        | One entry per key id and algorithm, since each key signs with two; a repeated pair of a known algorithm is malformed                                                                                                     |
| Expiry                  | TUF: ISO 8601 string, `YYYY-MM-DDTHH:MM:SSZ`                                   | `expires_at`: Unix seconds, UTC, as a JSON integer                                                                                                                                                                       |
| Hybrid signatures       | No way to require two algorithms per key                                       | A key counts only when its Ed25519 and its ML-DSA-65 signatures both verify                                                                                                                                              |
| Rollback after new keys | TUF: the client deletes its timestamp and snapshot when their keys are rotated | Each version counts for the keys that signed it, and only the current ones count                                                                                                                                         |

Why each difference, and what it costs:

- **No canonical JSON.** Canonical JSON makes the verifier parse a payload before it can check the
  signature, which widens what an attacker can reach with unsigned input, and it limits payloads to
  JSON. DSSE avoids canonicalisation for these reasons and signs the bytes as sent; these formats follow
  DSSE. The cost: the payload travels as base64, not as readable inline JSON.
- **Key id over raw keys.** The key id is the SHA-256 of the ASCII label `nolishido-key-id-v1`
  followed by each raw public key prefixed with its byte length as a big-endian 64-bit integer,
  Ed25519 first. It needs no canonicalisation, it names the hybrid pair as one key, and the length
  prefixes make every split of the input unambiguous. The cost: a TUF client computes other ids for
  the same keys.
- **Strict base64 and refused unknown members.** Each value has one accepted encoding, and a document
  means exactly what this build understands. This is stricter than DSSE and TUF; the signer of this
  project, `@nolishido/pack-sdk`, emits only the accepted form. The cost: a new member needs a client
  release that knows it before any document may carry it. An optional member is left out, never
  given as `null`. One exception to the duplicate rule: of a name repeated in the update endpoint's
  response only the last value is read, and that value is the one verified.
- **`alg` per entry.** It lets one envelope carry signatures of several algorithms for one key, and
  lets a client skip an algorithm it does not know (see "Crypto agility").
- **Unix seconds.** Expiry is an integer comparison with no date parsing. The cost: it is less
  readable by people.
- **Hybrid has no TUF expression.** A TUF threshold counts independent keys. The closest TUF form, one
  Ed25519 key and one ML-DSA key in a role with threshold 2, works only while the role has a single
  signer: once it has several (for example 2 of 3), the threshold can be met by signatures of one
  algorithm alone. TAP 21 (accepted in 2026) adds ML-DSA to TUF as a key type of its own and does not
  define hybrid or composite keys.

One check goes beyond what TUF and DSSE ask: Ed25519 public keys of small order are refused before any
signature is checked, so such a key never counts toward a threshold.

## Why hybrid, with both signatures required

- **ML-DSA is young.** It was standardised in FIPS 204 in August 2024. NIST notes in IR 8547 that
  early implementations of new algorithms can carry implementation errors and side-channel flaws. This
  has happened before: KyberSlash (2023-2024) was a timing flaw from secret-dependent division in
  several implementations of Kyber, the scheme behind ML-KEM, its reference code included. Kyber is a
  key-encapsulation scheme, not ML-DSA; it is cited for the class of risk.
- **Ed25519 alone has an end date.** A large enough quantum computer breaks it. NIST IR 8547 (final,
  October 2026) deprecates EdDSA after 2030 and disallows it after 2035.
- **Both required.** A forger has to break both: a flaw in the young scheme or its implementation is
  not enough, and neither is a quantum computer.

Positions on hybrid signatures differ, and this design takes the stricter side:

- **Europe.** A joint statement of 18 EU member states (November 2024) strongly recommends hybrid
  post-quantum deployment for most use cases. BSI (TR-02102-1, 2026-01) recommends a quantum-safe
  signature only in combination with a classical one, built as a concatenation that is valid only when
  every signature is valid; that is the construction used here. BSI's recommended classical schemes are
  the ECDSA family and do not include Ed25519, so this design follows BSI's construction, not its
  algorithm list. ML-DSA-65 is one of the two ML-DSA parameter sets BSI recommends. ANSSI (2023)
  requires hybrid in the end products it evaluates that include post-quantum protection, except for
  hash-based signatures.
- **United States.** NIST allows ML-DSA alone and accepts dual signatures when one component is
  NIST-approved; it describes hybrid as usually a temporary step before post-quantum only. NSA's CNSA
  2.0 does not require hybrid and specifies ML-DSA-87 for national security systems, a larger
  parameter set than the ML-DSA-65 used here.

Hybrid follows the construction the European agencies recommend and is allowed under NIST; it is not
the CNSA 2.0 profile.

Sizes per signing key:

| Algorithm | Public key  | Signature   |
| --------- | ----------- | ----------- |
| Ed25519   | 32 bytes    | 64 bytes    |
| ML-DSA-65 | 1,952 bytes | 3,309 bytes |

Each signing key adds 3,373 signature bytes to a document, about 4.5 KB once base64-encoded. Next to a
pack this is small; for a small document such as a timestamp, the signatures are most of its size.

## Crypto agility

- Every `signatures` entry names its algorithm, and an entry of an unknown algorithm is ignored, so a
  signer can add signatures of a new algorithm and an older client still verifies the ones it knows.
- Each algorithm is an adapter behind the `SignatureAlgorithm` port of `nolishido-trust`: `aws-lc-rs`
  on native targets; on wasm, the host's own cryptography (Node 26 `node:crypto` in
  `@nolishido/pack-sdk`). Adding an algorithm adds an adapter; algorithms are added, never swapped in
  place.
- Limit: the key format is a fixed pair (`keyid`, `ed25519`, `ml_dsa_65`), the key id covers both keys
  and the verifier requires both signatures. The envelope would not change to add an algorithm or to
  drop Ed25519, but the key format and the key id would need a new version, verified by a client
  release that knows it.

## What these formats give up

- **TUF tooling.** Existing TUF clients and repository tools cannot read, write or verify these
  formats, and key ids differ from TUF's.
- **External review.** The formats and the verifier have had no independent security audit. TUF has
  been reviewed and deployed widely for years; these formats are reviewed and tested only within this
  project: golden vectors shared by the Rust verifier and the TypeScript signer, Wycheproof vectors for
  both algorithms, mutation testing of the verification code and fuzzing by hand. The
  [threat model](../security/threat-model.md) says what stays open.
- **Forward compatibility.** Refusing unknown members means a format change needs a client release
  first.
- **Size.** Each signing key adds about 4.5 KB per document.

## Future TUF compatibility

The intent is to offer TUF-compatible formats when the reasons for these differences are gone and
someone needs them. The first two conditions make it possible; the third makes it worth doing:

- TUF can express what this design requires: a key that counts only with both a classical and a
  post-quantum signature (for example a composite key type), or this project decides that ML-DSA alone
  is enough, which TAP 21 already covers.
- A maintained Rust TUF library verifies ML-DSA.
- A third party needs to consume these documents with TUF tooling.

Compatibility would follow the agility rule: TUF formats added next to the current ones under their own
payload types, read by a client release that knows both, never a change of the current formats in place.
There is no date for it.

## References

- TUF specification: <https://theupdateframework.github.io/specification/latest/>
- TAP 21, ML-DSA signing scheme for TUF metadata: <https://github.com/theupdateframework/taps/blob/master/tap21.md>
- DSSE: <https://github.com/secure-systems-lab/dsse> (envelope, protocol and background)
- FIPS 204, Module-Lattice-Based Digital Signature Standard: <https://csrc.nist.gov/pubs/fips/204/final>
- NIST IR 8547, Transition to Post-Quantum Cryptography Standards: <https://csrc.nist.gov/pubs/ir/8547/final>
- KyberSlash: <https://eprint.iacr.org/2024/1049>
- Joint statement of EU member states on post-quantum cryptography:
  <https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/Crypto/PQC-joint-statement.pdf?__blob=publicationFile&v=5>
- BSI TR-02102-1: <https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/Publications/TechGuidelines/TG02102/BSI-TR-02102-1.pdf?__blob=publicationFile>
- ANSSI, views on the post-quantum transition (2023 follow up):
  <https://messervices.cyber.gouv.fr/documents-guides/follow_up_position_paper_on_post_quantum_cryptography.pdf>
- NSA CNSA 2.0 FAQ: <https://media.defense.gov/2022/Sep/07/2003071836/-1/-1/0/CSI_CNSA_2.0__FAQ_v2.2.PDF>
- Wycheproof: <https://github.com/C2SP/wycheproof>
