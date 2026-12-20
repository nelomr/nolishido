#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the Tauri config the updater end-to-end workflow merges into the neutral shell's build
// (`tauri build --config`), and only that workflow: the app version, the bundle's updater artifact,
// and the updater plugin's config key, set to the public key of the key the bundler signs the
// artifact with. The updater itself checks the artifact signature with the key of the verified
// release manifest.
//
//   node scripts/updater-e2e/write-build-config.ts --version <x.y.z> --pubkey-file <path> --out <path>
import { readFileSync, writeFileSync } from "node:fs";

import { requiredOptions } from "./required-options.ts";

const option = requiredOptions(["version", "pubkey-file", "out"]);

const config = {
  version: option("version"),
  bundle: { createUpdaterArtifacts: true },
  plugins: { updater: { pubkey: readFileSync(option("pubkey-file"), "utf8").trim() } },
};

writeFileSync(option("out"), `${JSON.stringify(config, null, 2)}\n`);
