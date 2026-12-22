# VerticalPack format

Read when: defining or changing the pack schema, adding a pack section, or rendering pack assets.

## Versioning

- The frozen pack manifest members are `format_version`, `id`, `publisher`, `version` and one member
  per section present (below). `format_version` is the integer `1`; a build refuses any other value as
  an unknown format version. The signed envelope (payload type `application/vnd.nolishido.pack+json`)
  is frozen with it.
- The catalog has its own version, `catalog_schema`; `1` and `2` are known. Its members, rules and codes
  are in the [catalog format](#catalog-format).
- Unknown members are refused: optional means "may be absent", never "anything goes". Nor does `null`
  mean absent: a section given as `null`, required or not, is refused as malformed. The catalog follows
  both rules at every level, with its own codes.

## Sections

| Section               | Member             | Required | Content                                                                                                                                                                                                                                                                       |
| --------------------- | ------------------ | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Identity              | `identity`         | Yes      | `name` per language; the id, publisher id and version are the top-level members `id`, `publisher` and `version`, not inside `identity`                                                                                                                                        |
| Catalog and templates | `catalog`          | Yes      | words, tables, input kinds, scopes, topics, profiles and question types ([catalog format](#catalog-format))                                                                                                                                                                   |
| API                   | `api`              | Yes      | `hosts` only (each must equal one of the publisher's allowed hosts). A later format version adds the base URL and, if the API sells prepaid credits, their token format, prefix and endpoints (`docs/architecture/modules.md`, credits); any new member needs a format change |
| Disclaimer            | `disclaimer`       | Yes      | `text`: legal text per language                                                                                                                                                                                                                                               |
| Theme                 | `theme`            | No       | design token overrides only (light theme), logo, workspace icon                                                                                                                                                                                                               |
| Companion             | `companion`        | No       | name and assets per companion state                                                                                                                                                                                                                                           |
| Blocks                | `blocks`           | No       | block layout per question type (default: standard blocks)                                                                                                                                                                                                                     |
| Entity kinds          | `entity_kinds`     | No       | kinds of user-named objects and their declarative validators                                                                                                                                                                                                                  |
| Onboarding            | `onboarding`       | No       | welcome screens and texts                                                                                                                                                                                                                                                     |
| Required modules      | `required_modules` | No       | array of code module ids the pack needs (e.g. a rail); refused if not built in                                                                                                                                                                                                |
| Assets                | `assets`           | No       | map from asset name to `media_type` and `data` (see "Assets and safety")                                                                                                                                                                                                      |

When an optional section is absent the core uses its neutral default and never fails for it. Unknown
members are refused at the top level, inside `identity`, `api`, `disclaimer` and each `assets` entry, and
everywhere in `catalog`, so any new member needs a format change.

## Rules of the members

| Member                                                         | Rule                                                                                                                                                                                  | Code                                                                         |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `id`, `publisher`, each of `required_modules`, each asset name | An [id](catalog-format.md#shapes) of 1 to 64 characters                                                                                                                               | `Member.Id`, `Member.Publisher`, `Member.RequiredModule`, `Member.AssetName` |
| `version`                                                      | An integer from 1 to 9007199254740991                                                                                                                                                 | `Member.Version`                                                             |
| `identity.name`                                                | Up to 100 characters per language, a [safe text](catalog-format.md#safe-texts) with at least one letter or digit                                                                      | `Member.Name`                                                                |
| `api.hosts`                                                    | Lower-case DNS host names of two labels or more, up to 253 characters, the last label starting with a letter; no port, address or final dot; an international name in its `xn--` form | `Member.ApiHost`                                                             |
| `disclaimer.text`                                              | Up to 20,000 characters per language, those of a [safe text](catalog-format.md#safe-texts) and line feeds, with at least one letter or digit                                          | `Member.Disclaimer`                                                          |
| `identity.name`, `disclaimer.text`                             | Exactly the languages of the catalog                                                                                                                                                  | `Member.NameLanguages`, `Member.DisclaimerLanguages`                         |
| `media_type` of an asset                                       | `image/png`, `image/jpeg`, `image/webp` or `image/svg+xml`                                                                                                                            | `Member.AssetMediaType`                                                      |

They are judged after the catalog. U+115F, U+1160, U+3164, U+FFA0, U+13441 and U+13442 show nothing and do
not count as letters; a later version of the app may also leave out a blank letter that Unicode adds. A
module or a host listed twice counts once. Show the legal text in a box of its own that scrolls, and cut the
height of the line of a name.

## Catalog format

The format of `catalog`, its limits, the codes it is refused with and how its answers and requests are
built are in [catalog-format.md](catalog-format.md#the-format). A pack whose catalog breaks it is refused
with a `Catalog.` code, when it is installed and each time it is loaded.

## Companion

- The core knows a generic companion slot with neutral states: `idle`, `thinking`, `success`,
  `warning`, `error`, `awaiting_signature`. It never knows a companion's name or look. The tray
  shows the same states.
- A pack may fill the slot with its own character; without a companion the slot is hidden and a discreet
  status indicator is shown instead.

## Assets and safety

- Assets live inside the signed pack, in the `assets` map: each name maps to `media_type` and `data`,
  where `data` is strict standard base64 (padded; anything else is refused as malformed).
- Size limits: 5 MiB per asset (5_242_880 bytes) and 25 MiB per pack (26_214_400 bytes), MiB = 2^20. The
  pack total is measured on the envelope bytes, before any parse; each asset is measured on its decoded
  bytes. A value strictly greater than its limit is refused; exactly the limit is accepted.
- A manifest holds at most 200,000 JSON values, itself included and `catalog` left out; more is
  `Oversized.Values`. The catalog has a [limit of its own](catalog-format.md#limits).
- An asset is an image and is shown only through `<img>`, where an SVG runs no script. The media type is
  not compared with the bytes. An asset may be animated by its own format, and the app decides whether it
  plays. Lottie needs a new media type.
- Patterns of a pack (input kinds, validators) are evaluated only with the Rust `regex-lite` crate (native
  or wasm; linear time, so no ReDoS), never with JS `RegExp` or in TS code.
- The HTTP executor allows HTTPS only, the pack's allowed hosts only, no redirects outside them, no
  loopback or private ranges, and bounded size and time. On the web the same executor policy runs in wasm
  before every `fetch` (HTTPS, allowed hosts, no literal private IPs); the CSP `connect-src` limited to
  the API host is the second layer.
- Rust is the only runtime verifier. `@nolishido/pack-sdk` is the publisher's authoring tool and validates
  packs with the same Rust verifier compiled to wasm, which holds the rules; its signature checks use
  the host's crypto (Node 26 `node:crypto`) through the signature port. Both share golden test vectors.

## Loading an installed pack

An install gives the full id, the version, the publisher and the SHA-256 of the envelope. The app records
them and gives them back: id, version and hash, with the keys of its publisher, to load the pack, and the
publisher to install its next version. A pack that differs from its record is refused, and so is a pack of
another publisher (`PublisherChanged`): a new author uses a new id. A newer version of a pack seen before
needs the recorded publisher (`PublisherNotRecorded`). An id is not a file name: name a stored pack by its
hash.

A load also takes the modules built into the app: a pack that requires a module that is not among them is
refused (`ModuleNotBuiltIn`) after every other check, so an earlier fault keeps its code, and a load given no
modules has none built in. Modules are judged at load too because one build may load what another
installed. A loaded pack gives its checked catalog.
