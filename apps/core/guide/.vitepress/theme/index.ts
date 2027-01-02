// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import "@nolishido/ui/styles.css";
// Without the fonts of the theme: those of the components are the only ones that are served.
import { inBrowser, type Theme } from "vitepress";
import DefaultTheme from "vitepress/theme-without-fonts";

import { announceStatus, returnFocusFromSearch } from "./keyboard-and-status.ts";

import "./guide.css";
import "./example-box.css";
// Last, so that its values win over those of guide.css.
import "./identity.css";

if (inBrowser) {
  returnFocusFromSearch();
  announceStatus();
}

export default {
  extends: DefaultTheme,
  enhanceApp({ router }) {
    // The theme names the page of an address that is not found by its number.
    router.onAfterRouteChange = () => {
      if (router.route.data.isNotFound === true) {
        router.route.data = { ...router.route.data, title: "Page not found" };
      }
    };
  },
} satisfies Theme;
