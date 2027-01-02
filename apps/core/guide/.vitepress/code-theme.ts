// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The one theme of the code. Its colours are properties of the style sheet of the guide, so it holds
// none. Words of the language, tags and commands are bold.
const ink = "var(--guide-code-ink)";
const name = "var(--guide-code-name)";
const quiet = "var(--guide-code-sign)";
const note = "var(--guide-code-note)";
const value = "var(--guide-code-value)";
const ground = "var(--vp-code-block-bg)";

const rule = (scope: string[], foreground: string, fontStyle?: string) => ({
  scope,
  settings: { foreground, ...(fontStyle !== undefined && { fontStyle }) },
});

export const codeTheme = {
  name: "nolishido-light",
  type: "light" as const,
  colors: { "editor.foreground": ink, "editor.background": ground },
  settings: [
    { settings: { foreground: ink, background: ground } },
    rule(
      ["punctuation", "meta.brace", "keyword.operator", "storage.type.function.arrow"],
      quiet,
      "",
    ),
    rule(
      [
        "string",
        "punctuation.definition.string",
        "constant.numeric",
        "constant.language",
        "constant.other.color",
        "support.constant",
        "keyword.other.unit",
      ],
      value,
    ),
    rule(["string.unquoted", "variable"], ink),
    rule(
      [
        "entity.other.attribute-name",
        "support.type.property-name",
        "support.type.property-name punctuation",
      ],
      name,
    ),
    rule(
      [
        "keyword",
        "keyword.control",
        "storage",
        "storage.type",
        "storage.modifier",
        "entity.name.tag",
        "entity.name.command",
        "entity.name.function.call.shell",
        "support.function.builtin.shell",
        "entity.name.function.macro",
        "meta.function-call.shell entity.name.function",
      ],
      ink,
      "bold",
    ),
    rule(["keyword.operator"], quiet, ""),
    rule(["comment", "punctuation.definition.comment"], note),
  ],
};
