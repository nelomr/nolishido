// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import vue from "@vitejs/plugin-vue";
import { configDefaults, defineConfig } from "vite-plus";

/** Security rules from eslint-plugin-security, run as an Oxlint JS plugin. */
const SECURITY = {
  "security/detect-buffer-noassert": "error",
  "security/detect-child-process": "error",
  "security/detect-disable-mustache-escape": "error",
  "security/detect-eval-with-expression": "error",
  "security/detect-new-buffer": "error",
  "security/detect-no-csrf-before-method-override": "error",
  "security/detect-non-literal-fs-filename": "error",
  "security/detect-non-literal-regexp": "error",
  "security/detect-non-literal-require": "error",
  "security/detect-possible-timing-attacks": "error",
  "security/detect-pseudoRandomBytes": "error",
  "security/detect-unsafe-regex": "error",
  "security/detect-bidi-characters": "error",
  "security/detect-invisible-characters": "error",
} as const;

/** Type-safety rules without options (docs/architecture/frontend.md, "TypeScript conventions"). */
const TYPE_SAFETY = {
  "typescript/no-unsafe-assignment": "error",
  "typescript/no-unsafe-member-access": "error",
  "typescript/no-unsafe-call": "error",
  "typescript/no-unsafe-return": "error",
  "typescript/no-unsafe-argument": "error",
  "typescript/no-non-null-assertion": "error",
  "typescript/no-unsafe-type-assertion": "error",
  "typescript/no-unnecessary-type-assertion": "error",
  "typescript/no-misused-promises": "error",
  "typescript/await-thenable": "error",
  "typescript/only-throw-error": "error",
  "typescript/switch-exhaustiveness-check": "error",
  "typescript/strict-boolean-expressions": "error",
  "typescript/prefer-nullish-coalescing": "error",
  "typescript/consistent-type-imports": "error",
  "typescript/explicit-module-boundary-types": "error",
} as const;

const LINE_OPTIONS = { skipBlankLines: true, skipComments: true } as const;

const DOMAIN_PATTERN = {
  group: ["**/adapters/**", "@tauri-apps/**", "vue", "vue/**", "node:*", "node:*/**"],
  message: "Domain imports only ports and domain modules.",
};

/** Layers of an app (docs/architecture/frontend.md). */
const TAURI_PATTERN = {
  group: ["@tauri-apps/**"],
  message: "Only an adapter talks to Tauri.",
};

/** Two steps up from a layer folder leave the feature. */
const FEATURE_OWN_PATTERN = {
  regex: "(?:^|/)\\.\\./(?:.*/)?\\.\\./",
  message: "A feature imports its own files and packages.",
};

const FEATURE_PATTERNS = [
  TAURI_PATTERN,
  { group: ["**/adapters/**"], message: "A feature talks to its port; app/ gives the adapter." },
  FEATURE_OWN_PATTERN,
];

const OUTSIDE_A_LAYER_PATTERN = {
  regex: ".*",
  message: "A file of a feature lives in the folder of its layer.",
};

const COMPOSABLE_PATTERN = {
  group: ["**/containers/**"],
  message: "A composable does not know the screen.",
};

const PRESENTATIONAL_MESSAGE = "Presentational: props in, events out.";

const PRESENTATIONAL_PATTERNS = [
  {
    group: ["pinia", "@pinia/**", "**/stores/**", "**/composables/**", "**/containers/**"],
    message: PRESENTATIONAL_MESSAGE,
  },
  { group: ["**/ports/**"], allowTypeImports: true, message: PRESENTATIONAL_MESSAGE },
];

/** What neither an adapter nor a port knows: the screen and its state. */
const SCREEN_IMPORTS = [
  "vue",
  "vue/**",
  "pinia",
  "@pinia/**",
  "**/stores/**",
  "**/composables/**",
  "**/components/**",
  "**/containers/**",
];

const ADAPTER_PATTERN = {
  group: SCREEN_IMPORTS,
  message: "An adapter knows its port and the platform.",
};

const PORT_PATTERN = {
  group: [...SCREEN_IMPORTS, "@tauri-apps/**", "**/adapters/**"],
  message: "A port is types: it knows nobody.",
};

/** The blocks of the UI package know neither the shell nor where data comes from. */
const BLOCK_PATTERN = {
  group: ["@tauri-apps/**", "pinia", "@pinia/**", "**/adapters/**", "**/ports/**"],
  message: PRESENTATIONAL_MESSAGE,
};

const TEST_FILES = ["**/tests/**", "**/*.test.ts", "**/*.spec.ts"];

export default defineConfig({
  plugins: [vue()],
  staged: {
    "*": "vp check --fix",
    "*.{rs,ts,mts,cts,tsx,js,mjs,cjs,vue,toml,yml,yaml,json}": "node scripts/process-references.ts",
  },
  fmt: {
    sortImports: {},
    ignorePatterns: ["CHANGELOG.md", "third_party/**"],
  },
  lint: {
    plugins: ["typescript", "vue", "vitest", "oxc", "unicorn", "import", "promise"],
    jsPlugins: [
      "eslint-plugin-security",
      { name: "vite-plus", specifier: "vite-plus/oxlint-plugin" },
    ],
    options: { typeAware: true, typeCheck: true },
    categories: { correctness: "error" },
    ignorePatterns: [
      "**/dist/**",
      "**/target/**",
      "coverage/**",
      "reports/**",
      ".stryker-tmp/**",
      "third_party/**",
    ],
    rules: {
      // Size and complexity limits.
      complexity: ["error", 8],
      "max-depth": ["error", 2],
      "max-lines": ["error", { max: 600, ...LINE_OPTIONS }],
      "max-lines-per-function": ["error", { max: 60, ...LINE_OPTIONS, IIFEs: true }],
      "max-statements": ["error", 25],
      "max-params": ["error", 5],
      "max-classes-per-file": ["error", 1],
      "max-nested-callbacks": ["error", 3],
      ...SECURITY,
      ...TYPE_SAFETY,
      "typescript/ban-ts-comment": [
        "error",
        {
          "ts-expect-error": "allow-with-description",
          "ts-ignore": true,
          "ts-nocheck": true,
          "ts-check": false,
        },
      ],
      "typescript/consistent-type-assertions": [
        "error",
        { assertionStyle: "as", objectLiteralTypeAssertions: "never" },
      ],
      "no-eval": "error",
      "no-implied-eval": "error",
      "no-new-func": "error",
      "no-script-url": "error",
      "import/no-cycle": "error",
      "typescript/no-explicit-any": "error",
      "vite-plus/prefer-vite-plus-imports": "error",
      "vitest/expect-expect": ["error", { assertFunctionNames: ["expect", "expect*"] }],
    },
    overrides: [
      // Before the rule of domain/, which replaces it there.
      {
        files: ["packages/core/ui/src/**"],
        rules: {
          "no-restricted-imports": ["error", { patterns: [BLOCK_PATTERN] }],
        },
      },
      {
        files: ["packages/core/*/src/domain/**"],
        rules: {
          "no-restricted-imports": ["error", { patterns: [DOMAIN_PATTERN] }],
          "no-restricted-properties": [
            "error",
            { object: "Date", property: "now", message: "Use a clock port." },
          ],
        },
      },
      // From the widest to the narrowest: the last one that matches a file is the one that applies.
      {
        files: ["apps/*/*/src/**"],
        rules: {
          "no-restricted-imports": ["error", { patterns: [TAURI_PATTERN] }],
        },
      },
      {
        files: ["apps/*/*/src/features/*/*/**"],
        rules: {
          "no-restricted-imports": ["error", { patterns: FEATURE_PATTERNS }],
        },
      },
      {
        files: ["apps/*/*/src/features/*/*.{ts,vue}"],
        rules: {
          "no-restricted-imports": ["error", { patterns: [OUTSIDE_A_LAYER_PATTERN] }],
        },
      },
      {
        files: ["apps/*/*/src/features/*/composables/**"],
        rules: {
          "no-restricted-imports": [
            "error",
            { patterns: [...FEATURE_PATTERNS, COMPOSABLE_PATTERN] },
          ],
        },
      },
      {
        files: ["apps/*/*/src/features/*/components/**"],
        rules: {
          "no-restricted-imports": [
            "error",
            { patterns: [...FEATURE_PATTERNS, ...PRESENTATIONAL_PATTERNS] },
          ],
        },
      },
      {
        files: ["apps/*/*/src/**/adapters/**"],
        rules: {
          "no-restricted-imports": ["error", { patterns: [FEATURE_OWN_PATTERN, ADAPTER_PATTERN] }],
        },
      },
      {
        files: ["apps/*/*/src/**/ports/**"],
        rules: {
          "no-restricted-imports": ["error", { patterns: [FEATURE_OWN_PATTERN, PORT_PATTERN] }],
        },
      },
      {
        files: ["scripts/**"],
        rules: {
          "security/detect-child-process": "off",
          "security/detect-non-literal-fs-filename": "off",
        },
      },
      {
        files: TEST_FILES,
        rules: {
          complexity: "off",
          "max-depth": "off",
          "max-lines": ["error", { max: 900, ...LINE_OPTIONS }],
          "max-lines-per-function": "off",
          "max-statements": "off",
          "max-nested-callbacks": ["error", 4],
          "security/detect-non-literal-fs-filename": "off",
          "security/detect-non-literal-regexp": "off",
        },
      },
    ],
  },
  run: {
    cache: true,
  },
  test: {
    globalSetup: ["./scripts/pack-verifier-global-setup.ts"],
    exclude: [...configDefaults.exclude, ".stryker-tmp/**", "reports/**"],
  },
});
