# @nolishido/pack-sdk

[![npm](https://img.shields.io/npm/v/@nolishido/pack-sdk?style=flat-square)](https://www.npmjs.com/package/@nolishido/pack-sdk)
[![Licence](https://img.shields.io/npm/l/@nolishido/pack-sdk?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)
[![Types included](https://img.shields.io/badge/types-included-blue?style=flat-square)](https://github.com/nelomr/nolishido/tree/main/packages/core/pack-sdk)

## What it is

The core architecture assigns this package the role of the publisher's authoring tool for packs; see the pack architecture notes linked below. None of it is implemented in 0.1. Version 0.1 exports only `PACKAGE_NAME`, the package name as a string; no other API exists yet.

## Status

Versions are 0.x: the public API may break in a minor release. Today the package contains no behaviour
beyond the name constant, so there is nothing to configure and no feature to rely on.

## Install

```sh
pnpm add @nolishido/pack-sdk@^0.1.0
```

## Requirements

- ESM only.
- TypeScript types are included (`dist/index.d.mts`).
- No runtime dependencies.

## Usage

```ts
import { PACKAGE_NAME } from "@nolishido/pack-sdk";

console.log(PACKAGE_NAME); // "@nolishido/pack-sdk"
```

## API

Version 0.1 exports only `PACKAGE_NAME`, the package name as a string; no other API exists yet.

| Export         | Type     | Description              |
| -------------- | -------- | ------------------------ |
| `PACKAGE_NAME` | `string` | The name of the package. |

## Stability

See the [semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Links

- [Repository](https://github.com/nelomr/nolishido)
- [Pack architecture](https://github.com/nelomr/nolishido/blob/main/docs/architecture/pack.md)
- [Contributing](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md): pull requests are not accepted.
- [Security](https://github.com/nelomr/nolishido/blob/main/SECURITY.md): how to report a vulnerability.

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE).
