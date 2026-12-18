# VerticalPack format

Read when: defining or changing the pack schema, adding a pack section, or rendering pack assets.

## Versioning

- At first, only the signed envelope and the pack manifest (`format_version`, id, publisher,
  version, sections present) are frozen.
- The catalog and templates payload has its own `catalog_schema` version, closed later, after a
  spike over representative question types.
- Unknown members are refused: optional means "may be absent", never "anything goes".

## Sections

| Section               | Required | Content                                                                                                                                       |
| --------------------- | -------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Identity              | Yes      | id, name per language, publisher id, version                                                                                                  |
| Catalog and templates | Yes      | question types, inputs, keywords, routes, fields, templates, profiles, modes                                                                  |
| API                   | Yes      | base URL and hosts (must be within the publisher's allowed hosts); if the API sells prepaid credits, their token format, prefix and endpoints |
| Disclaimer            | Yes      | legal text per language                                                                                                                       |
| Theme                 | No       | design token overrides only (light theme), logo, workspace icon                                                                               |
| Companion             | No       | name and assets per companion state                                                                                                           |
| Blocks                | No       | block layout per question type (default: standard blocks)                                                                                     |
| Entity kinds          | No       | kinds of user-named objects and their declarative validators                                                                                  |
| Onboarding            | No       | welcome screens and texts                                                                                                                     |
| Required modules      | No       | code modules the pack needs (e.g. a rail); refused if not installed                                                                           |

When an optional section is absent the core uses its neutral default and never fails for it.

## Companion

- The core knows a generic companion slot with neutral states: `idle`, `thinking`, `success`,
  `warning`, `error`, `awaiting_signature`. It never knows a companion's name or look. The tray
  shows the same states.
- A pack may fill the slot with its own character; without a companion the slot is hidden and a discreet
  status indicator is shown instead.

## Assets and safety

- Assets live inside the signed pack, with size limits of 5 MiB per asset and 25 MiB per pack.
- SVG is rendered only through `<img>` (no script execution); raster images are allowed; animations
  only as Lottie JSON validated as data.
- Pack patterns (keywords, validators) are evaluated only with the Rust `regex` crate (native or wasm;
  linear time, so no ReDoS), never with JS `RegExp` or in TS code.
- The HTTP executor allows HTTPS only, the pack's allowed hosts only, no redirects outside them, no
  loopback or private ranges, and bounded size and time. On the web the same executor policy runs in wasm
  before every `fetch` (HTTPS, allowed hosts, no literal private IPs); the CSP `connect-src` limited to
  the API host is the second layer.
- Rust is the only runtime verifier. `@nolishido/pack-sdk` is the publisher's authoring tool and validates
  packs with the same Rust verifier compiled to wasm, which holds the rules; its signature checks use
  the host's crypto (Node 26 `node:crypto`) through the signature port. Both share golden test vectors.
