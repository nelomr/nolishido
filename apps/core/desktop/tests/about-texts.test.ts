// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The About screen drawn with the texts of another language: whatever wording it draws that is neither
// one of those texts nor a value of the shell is its own.

import type { LoadState, LoadTexts } from "@nolishido/ui";
import { expect, test } from "vite-plus/test";

import {
  drawnTexts,
  elementsIn,
  readMarkup,
  rendered,
} from "../../../../packages/core/ui/tests/rendered-markup.ts";
import AboutPanel from "../src/features/about/components/about-panel.vue";
import type { AboutTexts } from "../src/features/about/components/about-texts.ts";
import type { AppInfo } from "../src/features/about/ports/app-info-port.ts";

const SPANISH: AboutTexts = {
  title: "Acerca de",
  product: "Producto",
  version: "Versión",
  identifier: "Identificador",
  unavailable: "La información de la aplicación no está disponible.",
};

const SPANISH_LOAD: LoadTexts = { loading: "Cargando…", retry: "Reintentar" };

const REPORTED: AppInfo = {
  productName: "Nolishido Core",
  version: "0.5.0",
  identifier: "com.nolishido.shell",
};

/** The attributes whose value a user reads or hears. */
const SPOKEN_ATTRIBUTES = ["alt", "aria-description", "aria-label", "placeholder", "title"];

/** Every wording of the screen: its texts in the order of the document, then what its attributes say. */
const wordingOf = async (state: LoadState<AppInfo>) => {
  const props = { state, loading: false, texts: SPANISH, loadTexts: SPANISH_LOAD };
  const screen = readMarkup(await rendered(AboutPanel, props));
  const spoken = elementsIn(screen).flatMap(({ attributes }) =>
    SPOKEN_ATTRIBUTES.flatMap((name) => attributes.get(name) ?? []),
  );
  return [...drawnTexts(screen).map(({ text }) => text), ...spoken];
};

test("Screen with other texts", async () => {
  expect({
    withValues: await wordingOf({ status: "success", data: REPORTED }),
    afterFailedLoad: await wordingOf({ status: "error" }),
  }).toEqual({
    withValues: [
      "Acerca de",
      "Producto",
      "Nolishido Core",
      "Versión",
      "0.5.0",
      "Identificador",
      "com.nolishido.shell",
    ],
    afterFailedLoad: [
      "Acerca de",
      "La información de la aplicación no está disponible.",
      "Reintentar",
    ],
  });
});
