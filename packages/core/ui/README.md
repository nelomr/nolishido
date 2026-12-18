# @nolishido/ui

[![npm](https://img.shields.io/npm/v/@nolishido/ui?style=flat-square)](https://www.npmjs.com/package/@nolishido/ui)
[![Licence](https://img.shields.io/npm/l/@nolishido/ui?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)
[![Types included](https://img.shields.io/badge/types-included-blue?style=flat-square)](https://github.com/nelomr/nolishido/tree/main/packages/core/ui)

## What it is

The core architecture assigns this package the presentational UI blocks and the block registry that maps a block id to a component; see the frontend architecture notes linked below. None of it is implemented in 0.1. Version 0.1 exports only `PACKAGE_NAME`, the package name as a string; no other API exists yet.

## Status

Versions are 0.x: the public API may break in a minor release. Today the package contains no behaviour
beyond the name constant, so there is nothing to configure and no feature to rely on.

## Install

```sh
pnpm add @nolishido/ui@^0.1.0
```

## Requirements

- ESM only.
- TypeScript types are included (`dist/index.d.mts`).
- No runtime dependencies.

## Usage

```ts
import { PACKAGE_NAME } from "@nolishido/ui";

console.log(PACKAGE_NAME); // "@nolishido/ui"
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
- [Frontend architecture](https://github.com/nelomr/nolishido/blob/main/docs/architecture/frontend.md)
- [Contributing](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md): pull requests are not accepted.
- [Security](https://github.com/nelomr/nolishido/blob/main/SECURITY.md): how to report a vulnerability.

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE).
