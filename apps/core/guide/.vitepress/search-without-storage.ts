// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The search of the theme keeps on the device of the reader whether its detailed list is open, with
// no option to turn that off. The guide has no such list, so the value is held in memory instead.
import type { Plugin } from "vite-plus";

const STORED = 'useLocalStorage("vitepress:local-search-detailed-list", ';

export const searchWithoutStorage = (): Plugin => {
  let replaced = false;
  return {
    name: "guide-search-without-storage",
    // The source of the component, before it is compiled.
    enforce: "pre",
    transform(code, id) {
      if (!id.endsWith("/VPLocalSearchBox.vue")) {
        return undefined;
      }
      replaced = code.includes(STORED);
      // The component imports `ref` already.
      return replaced ? { code: code.replace(STORED, "ref("), map: null } : undefined;
    },
    generateBundle() {
      // A new version of the theme may keep it in another way, which has to be looked at.
      if (this.environment.name === "client" && !replaced) {
        this.error(`the search has no ${STORED}to replace`);
      }
    },
  };
};
