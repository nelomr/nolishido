# VerticalPack format

Read when: defining or changing the pack schema, adding a pack section, or rendering pack assets.

## Versioning

- The frozen pack manifest members are `format_version`, `id`, `publisher`, `version` and one member
  per section present (below). `format_version` is the integer `1`; a build refuses any other value as
  an unknown format version. The signed envelope (payload type `application/vnd.nolishido.pack+json`)
  is frozen with it.
- The catalog has its own version, `catalog_schema`; `1`, `2` and `3` are known, and each has all that the
  one before has. `3` adds a [`help` of a value and the `units` of an amount](catalog-format.md#help-and-units).
  An app that does not know a number refuses the pack as `Catalog.UnknownSchema`. Its members, rules and
  codes are in the [catalog format](#catalog-format).
- Unknown members are refused: optional means "may be absent", never "anything goes". Nor does `null`
  mean absent: a section given as `null`, required or not, is refused as malformed. The catalog follows
  both rules at every level, with its own codes.

## Sections

| Section               | Member             | Required | Content                                                                                                                                |
| --------------------- | ------------------ | -------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Identity              | `identity`         | Yes      | `name` per language; the id, publisher id and version are the top-level members `id`, `publisher` and `version`, not inside `identity` |
| Catalog and templates | `catalog`          | Yes      | words, tables, input kinds, scopes, topics, profiles and question types ([catalog format](#catalog-format))                            |
| API                   | `api`              | Yes      | `hosts` only, a list with exactly one host (it must equal one of the publisher's allowed hosts); any new member needs a format change  |
| Disclaimer            | `disclaimer`       | Yes      | `text`: legal text per language                                                                                                        |
| Theme                 | `theme`            | No       | design token overrides only (light theme), logo, workspace icon                                                                        |
| Companion             | `companion`        | No       | name and assets of a character                                                                                                         |
| Blocks                | `blocks`           | No       | block layout per question type                                                                                                         |
| Entity kinds          | `entity_kinds`     | No       | kinds of user-named objects                                                                                                            |
| Onboarding            | `onboarding`       | No       | welcome screens and texts                                                                                                              |
| Required modules      | `required_modules` | No       | array of code module ids the pack needs; refused if not built in                                                                       |
| Assets                | `assets`           | No       | map from asset name to `media_type` and `data` (see "Assets and safety")                                                               |

An optional section may be absent. In `theme`, `companion`, `blocks`, `entity_kinds` and `onboarding` any
object is accepted today, and no code of this repository reads it. Unknown members are refused at the top
level, inside `identity`, `api`, `disclaimer` and each `assets` entry, and everywhere in `catalog`, so any
new member needs a format change.

## Rules of the members

| Member                                                         | Rule                                                                                                                                                                                                     | Code                                                                         |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `id`, `publisher`, each of `required_modules`, each asset name | An [id](catalog-format.md#shapes) of 1 to 64 characters                                                                                                                                                  | `Member.Id`, `Member.Publisher`, `Member.RequiredModule`, `Member.AssetName` |
| `version`                                                      | An integer from 1 to 9007199254740991                                                                                                                                                                    | `Member.Version`                                                             |
| `identity.name`                                                | Up to 100 characters per language, a [safe text](catalog-format.md#safe-texts) with at least one letter or digit                                                                                         | `Member.Name`                                                                |
| `api.hosts`                                                    | Exactly one host: a lower-case DNS host name of two labels or more, up to 253 characters, the last label starting with a letter; no port, address or final dot; an international name in its `xn--` form | `Member.ApiHost`                                                             |
| `disclaimer.text`                                              | Up to 20,000 characters per language, those of a [safe text](catalog-format.md#safe-texts) and line feeds, with at least one letter or digit                                                             | `Member.Disclaimer`                                                          |
| `identity.name`, `disclaimer.text`                             | Exactly the languages of the catalog                                                                                                                                                                     | `Member.NameLanguages`, `Member.DisclaimerLanguages`                         |
| `media_type` of an asset                                       | `image/png`, `image/jpeg`, `image/webp` or `image/svg+xml`                                                                                                                                               | `Member.AssetMediaType`                                                      |

They are judged after the catalog. A module or a host listed twice counts once. Show the legal text in a
box of its own that scrolls, and cut the height of the line of a name.

## Catalog format

The format of `catalog`, its limits, the codes it is refused with and how its answers and requests are
built are in [catalog-format.md](catalog-format.md#the-format). A pack whose catalog breaks it is refused
with a `Catalog.` code, when it is installed and each time it is loaded.

## Assets and safety

- Assets live inside the signed pack, in the `assets` map: each name maps to `media_type` and `data`,
  where `data` is strict standard base64 (padded; anything else is refused as malformed).
- Size limits: 5 MiB per asset (5_242_880 bytes) and 25 MiB per pack (26_214_400 bytes), MiB = 2^20. The
  pack total is measured on the envelope bytes, before any parse; each asset is measured on its decoded
  bytes. A value strictly greater than its limit is refused; exactly the limit is accepted.
- A manifest holds at most 200,000 JSON values, itself included and `catalog` left out; more is
  `Oversized.Values`. The catalog has a [limit of its own](catalog-format.md#limits).
- An asset is an image. Show an asset only through `<img>`, where an SVG runs no script. The media type is
  not compared with the bytes.
- Patterns of a pack's input kinds are evaluated only with the Rust `regex-lite` crate (native or wasm;
  linear time, so no ReDoS), never with JS `RegExp` or in TS code.
- Rust is the only runtime verifier. `@nolishido/pack-sdk` is the publisher's authoring tool and validates
  packs with the same Rust verifier compiled to wasm, which holds the rules; its signature checks use
  the host's crypto (Node 26 `node:crypto`) through the signature port. Both share golden test vectors.

## Loading an installed pack

An install gives the full id, the version, the publisher and the SHA-256 of the envelope. The app records
them and gives them back: id, version and hash, with the keys of its publisher, to load the pack, and the
publisher to install its next version. A pack that differs from its record is refused, and so is a pack of
another publisher (`PublisherChanged`): a new author uses a new id. With no recorded publisher, a pack
seen before is accepted only at the highest version seen, and only if the current keys of its publisher have
reached it (`PublisherNotRecorded`). An id is not a file name: name a stored pack by its hash.

A load also takes the modules built into the app: a pack that requires a module that is not among them is
refused (`ModuleNotBuiltIn`) after every other check, so an earlier fault keeps its code, and a load given no
modules has none built in. Modules are judged at load too because one build may load what another
installed. A loaded pack gives its checked catalog and its API host.

## Asking the API of a pack

Before the request of a question is sent, the person has to see what will be sent. The plan of `nolishido-engine`
meets that duty: it judges every value, shows them with the full address and what was left out, and only it gives the
request, once. An amount in a plan has the [unit](catalog-format.md#help-and-units) that the catalog names
for it; the number is the one given and sent. The request ends with its reply in an answer or a failure and a receipt; the crate sends nothing itself.
`nolishido-plan-executor` sends it: over HTTPS, only to the host of the pack, and only when the pack just loaded has the
signed bytes that the plan was made from.
A kind of value that needs a check, beyond its form, comes with a module id in `required_modules`. When a new version
of the pack adds or renames such a kind, it requires a new module id, so that a build with the old check refuses it.
