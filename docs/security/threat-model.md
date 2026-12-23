# Threat model

Read when: auditing these crates, deciding whether to rely on them, or changing what they take from outside.

It covers the crates `nolishido-trust`, `nolishido-updater` and `nolishido-pack`, and the npm package
`@nolishido/pack-sdk`, whose verifier is `nolishido-pack` compiled to wasm. It says what they protect and from
whom, what stops each attack and where that is written and tested, and what stays open. They have had no
independent security audit.

It describes the `main` branch. A published version has what [CHANGELOG.md](../../CHANGELOG.md) lists up to its
number.

Of `nolishido-engine` it covers what is [asked of an API and what comes back](#4-what-is-asked-and-what-comes-back);
[its README](../../crates/core/engine/README.md) says what its guard does not see. Not covered: the other crates and
packages of this repository, and the apps that use these ones.

This page lists the limits of the design. A fault is reported as [SECURITY.md](../../SECURITY.md) says and
published with its correction, so it is not listed here before that.

## What is protected

- **The installed app.** An update replaces it, so whoever controls an update runs code as the user.
- **What is trusted**: the root embedded in the app, its later versions, and the versions already seen.
- **What a pack may do**: the text it shows, the one API host it names and the built-in modules it requires. A
  pack carries no code.
- **The arrival of updates**, and that the user knows when they stop arriving.

The Rust crates never hold a private key or a secret of the user. The SDK signs with the keys given to each call
and stores none.

## Where outside data comes in

```mermaid
flowchart LR
    Host["Release host, network"] -->|"1. roots, manifest, timestamp, artifact"| Updater["nolishido-updater"]
    Registry["Registry host, network"] -->|"2. publishers list, index, pack"| App["App: fetches and stores"]
    App -->|"2, 3"| Pack["nolishido-pack"]
    Publisher["Publisher"] -->|"3. what a signed pack says"| Registry
    API["API"] -->|"4. response"| App
    Js["Node or a page"] -->|"5. cryptography, inputs"| Wasm["pack-sdk (wasm)"]
    Updater --> Trust["nolishido-trust"]
    Pack --> Trust
    Wasm --- Pack
```

The updater fetches its own documents. Nothing here fetches a list, an index or a pack, keeps their versions on
disk, or sends a request to an API: the app does. The updater gives no command to the web view; those
of the Tauri plugin that it uses are in the duties.

## Who is trusted, and what follows if they fail

Everything rests on the keys that the root metadata lists. The crates check signatures. They cannot check how a
key is kept, or that two roles are in different hands; a key that serves two roles loses both at once. This page
does not say how any operator, that of the official app included, keeps its keys or meets the duties below.

A role is lost when somebody else holds a threshold of its keys. Each row is that loss alone.
A confirmed check is defined in the [glossary](../architecture/glossary.md).

| Lost                                                             | What it gives                                                                                                                                                                                                                                                                                                   | What it does not give                                                                                                                       |
| ---------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| The network or the host, with no key                             | Updates stop, or the last documents are repeated until they expire                                                                                                                                                                                                                                              | Anything installed that the keys did not sign                                                                                               |
| `timestamp`, with the host or the network                        | An app is kept on, or moved to, any release already signed that is not below its floor, until its manifest expires, and its checks count as confirmed                                                                                                                                                           | A release that nobody signed, or one below the floor                                                                                        |
| `release`                                                        | Any release can be signed. The manifest also names the minisign key, so that last check is no obstacle here                                                                                                                                                                                                     | An install by itself: the app also asks for a timestamp that names that manifest. This holds only while who has `release` cannot obtain one |
| `release` and `timestamp`, with the host or the network          | **Any code**, in each app whose user accepts the update                                                                                                                                                                                                                                                         | -                                                                                                                                           |
| `publishers`                                                     | A list with any publisher, key and host. One with a very high version stops new installs and updates of packs until its key is replaced                                                                                                                                                                         | Its use: the registry index names the exact list                                                                                            |
| `registry`                                                       | Any version that a listed publisher has signed and the app's floor allows, or no pack at all                                                                                                                                                                                                                    | A pack without its publisher's signature                                                                                                    |
| `publishers` and `registry`                                      | Any pack: its texts, its API host and its choice of built-in modules                                                                                                                                                                                                                                            | Code of its own                                                                                                                             |
| The keys of a publisher                                          | Any version of its packs, within the hosts that the list gives it                                                                                                                                                                                                                                               | An install before the index lists it, or a pack of another publisher                                                                        |
| A third-party root (feature `third-party-roots`, off by default) | What the four rows above say, for the packs under that root                                                                                                                                                                                                                                                     | A release, a timestamp, a licence, or a pack of another root                                                                                |
| `root`                                                           | **Everything**                                                                                                                                                                                                                                                                                                  | -                                                                                                                                           |
| Write access to the app's data                                   | The later roots and the versions seen can be erased, so older documents that are still valid pass again. The time of the last confirmed check can be changed, so a freeze is not told. The record of a pack and the keys of its publisher can be replaced, if the app keeps them there, and then any pack loads | Going below the embedded root or the running version                                                                                        |
| Node or the page that runs the wasm verifier                     | Every verdict: it does the cryptography                                                                                                                                                                                                                                                                         | -                                                                                                                                           |
| The user's account or the system                                 | The app itself can be replaced. Out of scope                                                                                                                                                                                                                                                                    | -                                                                                                                                           |

The `licence` role is reserved: nothing here reads what it signs.

New root metadata, signed by the root keys, replaces a key of any role. Nothing stands above the root. If a
threshold of its keys is stolen, the thief can sign the next root as well as its owner. If they are lost, no next
root can be signed, and updates end when the last one expires. The way out of both is a new build of the app that
reaches the user by another road.

## What stops each attack

The names are those of [TUF](https://theupdateframework.io/docs/security/) where it has one. The letters are those
of STRIDE: spoofing, tampering, denial of service, elevation of privilege. Repudiation and disclosure have no
row, since these crates keep no audit log and no secret of the user (what the release host learns is in the limits);
nor have extraneous dependencies, since no document names any. Loss of keys is the table above. `trust/`, `updater/` and `pack/` stand for
`crates/core/<name>/`. The figures of the limits are in [signatures.md](../architecture/signatures.md),
[pack.md](../architecture/pack.md) and the README of each crate.

### Any signed document

| Attack                                             | What stops it                                                                                 | Code                                                                          | Tests                                                                                                                                                                                                             | What stays open                                                                                                                                                |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S: a forged signature, or one algorithm broken     | A key counts only with a valid Ed25519 and a valid ML-DSA-65 signature                        | `trust/src/domain/envelope.rs`                                                | `trust/tests/envelope/hybrid_signature_per_key.rs`, `trust/tests/wycheproof/`                                                                                                                                     | Faults of the cryptographic libraries                                                                                                                          |
| S: one kind of document shown as another           | The signature covers the type, and each role signs one type                                   | `trust/src/domain/pae.rs`, `trust/src/domain/role_payload_type.rs`            | `trust/tests/envelope/signatures_cover_type_and_payload.rs`, `trust/tests/root_metadata/release_and_licence_envelopes_carry_their_payload_type.rs`                                                                | -                                                                                                                                                              |
| S: a false key id, a weak key, a key counted twice | Key ids are computed again; keys of small order are refused; a threshold counts distinct keys | `trust/src/domain/key_id.rs`, `trust/src/domain/ed25519_key_policy.rs`        | `trust/tests/root_metadata/declared_key_ids_match_their_keys.rs`, `trust/tests/envelope/small_order_ed25519_keys.rs`, `trust/tests/envelope/role_threshold.rs`                                                    | -                                                                                                                                                              |
| E: a stranger replaces the root                    | A threshold of the keys of root N and of root N+1 sign root N+1                               | `trust/src/domain/root_metadata.rs`                                           | `trust/tests/root_metadata/root_rotation.rs`                                                                                                                                                                      | A stolen root, as above                                                                                                                                        |
| E: a third-party root signs a release              | Such a root is used for its publishers and registry only                                      | `trust/src/domain/role_scope_policy.rs`                                       | `trust/tests/root_metadata/third_party_keys_never_sign_a_release_manifest.rs`                                                                                                                                     | The user confirms its fingerprint by another way                                                                                                               |
| T: a document read in two ways                     | Unknown and repeated members and loose base64 are refused                                     | `trust/src/adapters/envelope_json.rs`, `pack/src/adapters/unique_name_map.rs` | `trust/tests/envelope/unknown_envelope_members.rs`, `pack/tests/install/names_unique_in_the_manifest.rs`, `trust/tests/envelope/envelope_shape.rs`, `trust/tests/root_metadata/unknown_trust_metadata_members.rs` | The sections of a pack that no code reads yet take any object. Of a name repeated in the update response only the last value is read, and that one is verified |
| D: many signatures to verify                       | One entry per key and algorithm                                                               | `trust/src/domain/envelope.rs`                                                | `trust/tests/envelope/one_signature_per_key_and_algorithm.rs`                                                                                                                                                     | -                                                                                                                                                              |

### 1. Updates

| Attack                                         | What stops it                                                                                                                          | Code                                                                                         | Tests                                                                                                                                                                     | What stays open                                                                                                        |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| T: arbitrary installation                      | The artifact has the size and the SHA-256 of the signed manifest, then its minisign signature is checked                               | `updater/src/adapters/release_verification.rs`, `updater/src/domain/artifact_check.rs`       | `updater/tests/release_verification/download_checked_against_the_manifest.rs`, and for minisign the end-to-end run, `.github/workflows/updater-e2e.yml`                   | The Tauri plugin writes the files and runs the installer                                                               |
| T: wrong installation                          | The version and the url offered are those of the manifest, for the platform that runs                                                  | `updater/src/domain/offer_match.rs`                                                          | `updater/src/domain/offer_match/tests.rs`, `updater/tests/release_verification/target_of_the_running_platform.rs`                                                         | -                                                                                                                      |
| T: rollback                                    | No release older than the running one or than the newest one verified                                                                  | `updater/src/domain/version_floor.rs`                                                        | `updater/tests/release_verification/newest_verified_release_is_a_floor.rs`, `updater/tests/release_verification/version_floor.rs`                                         | The second floor lasts while its file does and while the current `release` keys verify it                              |
| D: indefinite freeze                           | Every check needs a timestamp that has not expired. The user is told after 14 days without a confirmed check and two failures in a row | `updater/src/domain/release_expiry.rs`, `updater/src/domain/check_run.rs`                    | `updater/tests/release_verification/every_check_confirms_the_release.rs`, `updater/src/domain/check_run/tests.rs`                                                         | Old answers confirm a check until their timestamp expires. An app that is closed before its second check does not tell |
| D: endless data                                | Each request has a limit of bytes and of time, and follows no redirect                                                                 | `updater/src/adapters/limited_http_client.rs`                                                | `updater/src/adapters/limited_http_client/tests.rs`, `updater/src/adapters/reqwest_release_source/tests.rs`, `updater/src/adapters/tauri_glue/artifact_download/tests.rs` | An artifact is held in memory                                                                                          |
| D: fast-forward                                | The newest release seen counts only while the current `release` keys verify it, so replacing them frees it                             | `updater/src/adapters/release_verification.rs`                                               | `updater/tests/release_verification/newest_verified_release_is_a_floor.rs`                                                                                                | A version already installed stays a floor                                                                              |
| T: a kept file is changed                      | The roots are verified again from the embedded one, and the kept manifest by its signature                                             | `updater/src/adapters/root_chain_loading.rs`, `updater/src/adapters/release_verification.rs` | `updater/tests/release_verification/root_chain_kept_with_the_embedded_root_as_floor.rs`, `updater/tests/release_verification/newest_verified_release_is_a_floor.rs`       | Erasing them, and the time of the last confirmed check                                                                 |
| T: mix-and-match                               | The timestamp names the manifest by SHA-256 and version                                                                                | `updater/src/domain/timestamp_binding.rs`                                                    | `updater/tests/release_verification/timestamp_binds_the_manifest.rs`                                                                                                      | -                                                                                                                      |
| S: a key that was replaced is used             | Each check looks for later roots first                                                                                                 | `updater/src/adapters/root_chain_walk.rs`                                                    | `updater/tests/release_verification/root_rotation_chain_followed.rs`                                                                                                      | A host can hide a later root, so the old key works for that app until its root expires                                 |
| D: a host that blocks updates                  | Nothing: it can only be told, as a freeze is                                                                                           | -                                                                                            | -                                                                                                                                                                         | The whole attack                                                                                                       |
| S: release notes that show other than they say | An invisible character is shown as its code                                                                                            | `updater/src/domain/shown_notes.rs`                                                          | `updater/src/adapters/tauri_glue/tests.rs`                                                                                                                                | Notes that lie, or that are very long                                                                                  |

### 2. Lists, indexes and packs on their way

| Attack                                                        | What stops it                                                                                               | Code                                                                              | Tests                                                                                                                                             | What stays open                                                                                                                                                                                                                     |
| ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T: a pack changed, or approved by nobody                      | The index gives its version, size and SHA-256, and its publisher signs it                                   | `pack/src/adapters/pack_installation.rs`                                          | `pack/tests/install/publisher_signature_and_registry_countersignature.rs`                                                                         | -                                                                                                                                                                                                                                   |
| T: rollback                                                   | The version seen under a threshold of the current keys is a floor                                           | `trust/src/domain/acquisition_gate.rs`, `pack/src/domain/pack_rollback.rs`        | `trust/tests/acquisition_metadata/anti_rollback_of_metadata.rs`, `pack/tests/install/anti_rollback_of_packs.rs`                                   | The app keeps the versions seen; the store of the crate is in memory                                                                                                                                                                |
| D: fast-forward                                               | A version counts for the keys that signed it, so replacing them frees it                                    | `trust/src/domain/role_keys.rs`                                                   | `trust/tests/acquisition_metadata/anti_rollback_of_metadata.rs`                                                                                   | It waits for that new key                                                                                                                                                                                                           |
| T: mix-and-match                                              | The index names the publishers list by version and SHA-256                                                  | `trust/src/domain/registry_index.rs`                                              | `trust/tests/acquisition_metadata/registry_index_pins_the_publishers_list.rs`                                                                     | -                                                                                                                                                                                                                                   |
| S: an expired list or index, or a pack taken out of the index | An expired one is refused when it is acquired, and a pack that the index does not list when it is installed | `trust/src/domain/acquisition_gate.rs`, `pack/src/domain/registry_entry_check.rs` | `trust/tests/acquisition_metadata/expired_metadata_refused_for_acquisition.rs`, `pack/tests/install/revoked_pack_refused.rs`                      | What was acquired is not judged again. An old index passes until it expires where no newer one was seen, and nobody is told. An installed pack loads with no network, so it goes on after the list or the index expires or drops it |
| D: huge documents                                             | Bytes are measured before anything is read, and the values of a pack before they are built                  | `trust/src/domain/metadata_kind.rs`, `pack/src/domain/size_limits.rs`             | `trust/tests/acquisition_metadata/size_of_trust_metadata.rs`, `pack/tests/install/size_limits.rs`, `pack/tests/install/values_of_the_manifest.rs` | Reading takes several times the memory of the bytes                                                                                                                                                                                 |
| S: another publisher takes the id of a pack                   | The publisher is the one recorded                                                                           | `pack/src/domain/recorded_publisher.rs`                                           | `pack/tests/install/pack_keeps_its_publisher.rs`                                                                                                  | The app keeps the record. If it is lost, an update can be refused until the app forgets that pack                                                                                                                                   |
| T: a stored pack is swapped                                   | A load compares it with the recorded id, version and SHA-256                                                | `pack/src/adapters/pack_verification.rs`                                          | `pack/tests/install/loaded_pack_is_the_one_recorded.rs`                                                                                           | Who can write the record                                                                                                                                                                                                            |

### 3 and 4. What a pack or a response says

| Attack                                     | What stops it                                                                                         | Code                                                                     | Tests                                                                                    | What stays open                                                                                                                     |
| ------------------------------------------ | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| E: a pack calls other hosts                | It names one host, equal to one that the publishers list gives its publisher                          | `pack/src/domain/api_host_policy.rs`                                     | `pack/tests/install/api_hosts_within_the_publishers_allowed_hosts.rs`                    | It is checked at install only, so an installed pack keeps a host that the list drops later. The request itself, which the app sends |
| E: a pack asks for code                    | It names modules that are built in, or it is refused                                                  | `pack/src/domain/module_policy.rs`                                       | `pack/tests/install/required_modules_must_be_built_in.rs`                                | -                                                                                                                                   |
| T: a value changes the request             | Values are checked by kind and percent-encoded                                                        | `pack/src/domain/catalog/percent_encoding.rs`                            | `pack/tests/catalog_format/values_cannot_change_the_route.rs`                            | -                                                                                                                                   |
| D: a slow pattern                          | A closed syntax, with limits, in an engine of linear time                                             | `pack/src/domain/catalog/pattern_text.rs`                                | `pack/tests/catalog_format/bounded_patterns.rs`                                          | -                                                                                                                                   |
| S: text that reads as another              | No invisible character in any text that the crate reads; hosts and ids are plain ASCII                | `pack/src/domain/catalog/text_check.rs`, `pack/src/domain/shown_text.rs` | `pack/tests/catalog_format/safe_texts.rs`, `pack/tests/install/names_and_legal_texts.rs` | Letters that look alike or that run from right to left, and texts that are false                                                    |
| S: an asset that runs                      | Four types of image                                                                                   | `pack/src/domain/media_type.rs`                                          | `pack/tests/install/media_types_of_assets.rs`                                            | The type is not compared with the bytes. Show an asset only through `<img>`                                                         |
| T: a response adds lines or invisible text | A line break becomes a space and an invisible character its code; a value is never read as a template | `pack/src/domain/catalog/value_text.rs`                                  | `pack/tests/catalog_format/response_text_cannot_add_a_line.rs`                           | A line may hold received text: see the duties                                                                                       |
| D: a huge response or answer               | Limits of values read and of text written                                                             | `pack/src/domain/catalog/answer_rendering.rs`                            | `pack/tests/catalog_format/bounded_answers.rs`                                           | The bytes of a response are limited by the app                                                                                      |

### 4. What is asked and what comes back

For an app that asks through `nolishido-engine`:

| Attack                              | What stops it                                                                                          | Code                                   | Tests                                                                                                         | What stays open                                                                                        |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------ | -------------------------------------- | ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| I: a secret goes out in a value     | The guard judges each value, sent or not, before anything else reads it                                | `engine/src/domain/value_admission.rs` | `engine/tests/question_plan/every_value_passes_the_guard.rs`                                                  | The secrets that the guard does not know. It refuses a value of over 2,000 characters, a list included |
| T: more is sent than the person saw | The plan shows each value, what was left out and the full address, and only it gives the request, once | `engine/src/domain/plan.rs`            | `engine/tests/question_plan/what_a_plan_shows.rs`, `engine/tests/question_plan/one_plan_gives_one_request.rs` | The app has to show the plan. Letters that look alike are told only by the address                     |
| S: a mistyped or false code         | Value checks of the modules that the pack requires                                                     | `engine/src/domain/genuine_values.rs`  | `engine/tests/question_plan/checks_of_values_by_kind.rs`                                                      | A wrong account whose digits are right, and a kind that the check does not know                        |
| S: a reply that is no answer        | Only JSON of status 200, up to 1 MiB, is read, and no text of an error is given                        | `engine/src/domain/http_reply.rs`      | `engine/tests/run_receipt/`                                                                                   | Nothing proves that the reply came from the host: the app fetches it                                   |
| R: what was asked is denied         | A receipt says what was asked, when and its cost                                                       | `engine/src/domain/receipt.rs`         | `engine/tests/run_receipt/what_a_receipt_holds.rs`                                                            | It is a note for its owner: it is not signed and proves nothing to others                              |

### 5. The wasm verifier

| Attack                            | What stops it                                                   | Code                                | Tests                                                                                       | What stays open                                                                                               |
| --------------------------------- | --------------------------------------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| S: the host answers something odd | Only `true` is a valid signature and only 32 bytes are a digest | `trust/src/adapters/host_answer.rs` | `trust/tests/host_answer/`, `packages/core/pack-sdk/tests/pack_sdk_validation_host.test.ts` | A host that answers `true` accepts all. The verdict is worth what the page or the process that asks for it is |

## Limits of the whole

- A signature says who signed. It does not say that a release is good or that a pack is true: that is review.
- Their dependencies are relied on and were not examined, among them `aws-lc-rs`, Tauri and its updater plugin,
  `reqwest`, `rustls`, `serde_json`, `url` and `regex-lite`; so is `node:crypto` of Node.
- How the app first reaches the user, how it and these crates are built and published, and their dependencies are
  outside this page. Whoever controls one of them controls every app that takes it.
- The clock of the computer is trusted: set back, it keeps old documents fresh and delays the notice; set forward, it
  makes good ones expire.
- The release host sees the address of the computer, when it checks, the version of its root and the artifact that it
  downloads. The updater sends no identifier, no version of the app and no name of itself.
- The end-to-end test of an update runs on macOS only.
- No reproducible build is claimed, that of the wasm of `@nolishido/pack-sdk` included.

## Duties

Of whoever builds an app on these crates:

- Keep what an install reports and the versions seen, in a store that lasts and that other programs do not write.
- Before each install, walk to the newest root (`walk_root_chain`), then acquire the list and the index again: with
  an older root a replaced key still counts.
- Give the app a version of three numbers, such as 1.4.0: with any other no update is offered, and only the log says
  so.
- With `verify_release` alone, without the Tauri plugin of the crate: walk the root chain first, keep it and the
  newest manifest verified and give them back, compare the url and the version offered with those of the update, and
  check the artifact with `check_artifact` and its minisign signature.
- Limit what is fetched: `MetadataKind::byte_limit` for a list or an index, the size in the index for a pack, never
  over 25 MiB, and a limit of your own for a response.
- Send a request as a `GET` over HTTPS, only to the host of the pack, never to a private address, and follow no redirect to
  another host.
- Show the person the plan of a question before its request is sent.
- Show the texts of a pack and the lines of an answer as plain text. A line may hold received text: never read it as
  markup or as instructions, nor pass it on as if the app had written it.
- Next to the name of a pack show its id and its publisher, and its root, when third-party roots are built in.
- Give no window a permission of the Tauri updater plugin (`updater:`): its commands check and install by the
  configuration of the plugin, without the checks of this page.

Of whoever signs and serves:

- Hold `release`, `timestamp` and the release host apart. A timestamp says that a release is the current one; it is
  not a second opinion on it.
- Give a timestamp and an index a short life: an old one passes until it expires.
- Give `release`, `publishers` and `registry` one key each, or a threshold of all their keys, and never add a key to one
  of them without taking another out. What an app has seen is a floor only while enough of the current keys signed it.
- Publish the root that lists a key before that key signs anything. From then on the keys that it replaced sign nothing,
  and versions go on rising.
- Give each version number to one list, or one index, for good. A correction takes the next number.
- List a key under one publisher only, and never list again a key that was taken out: its old versions would count
  again.
- Follow a bad release with a higher one. An app that has seen it refuses the one before.
- Run `validatePack` on what `signPack` gives: it signs the bytes as given.

## Scope of an audit

- **Code**: `crates/core/{trust,updater,pack,engine}/src` and `packages/core/pack-sdk/src`. The lines of the four
  crates without blanks and comments, the tests inside `src` included:
  `git ls-files 'crates/core/trust/src/*.rs' 'crates/core/updater/src/*.rs' 'crates/core/pack/src/*.rs' 'crates/core/engine/src/*.rs' | xargs cat | grep -cvE '^[[:space:]]*(//|$)'`.
- **First**: `trust/src` and `updater/src`, then `pack/src` without `domain/catalog`, then the catalog.
- **Cryptography**: `aws-lc-rs` in native builds, for signatures and SHA-256; the functions of the host in wasm; for
  TLS, `rustls` with the provider that the app installs; minisign in the Tauri plugin. No algorithm is written here.
- **Closed parts**: none is needed. The official app is closed, but all that this page describes is built and tested
  from this repository, with no account and no secret, except the end-to-end run, which needs a GitHub-hosted runner.
- **Tests, fuzzing and CI**: [testing.md](../testing.md). Fuzzing is run by hand, not continuously.

Questions worth asking:

1. Can any order of documents, times and failures make a client trust less than TUF would, given the
   [differences](../architecture/signatures.md#where-the-formats-differ-from-tuf-and-dsse)?
2. Is the hybrid rule sound with its key id and its signed bytes, also when a key serves several roles?
3. Are rotation, the kept roots and the version floors right together, recovery from a stolen key included?
4. Is there a way from the update response to an install that the signed manifest does not name, the Tauri plugin
   included?
5. Can a pack that is signed and hostile exhaust the app, deceive a person or leave its hosts?
6. Do the native verifier and the wasm one agree on every input?

## When this page changes

With the change that adds a way in for outside data, or that changes a role, a limit, a floor, what an app must keep
or a file named here.
