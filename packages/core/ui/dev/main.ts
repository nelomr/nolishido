// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { createApp } from "vue";

import "../src/styles/styles.css";
import EveryPart from "./every-part.vue";
import LongPage from "./long-page.vue";
import LongTable from "./long-table.vue";

// With `?rows=` the page holds one table of that many rows, and its first drawing is measured. With
// `?foot` it is one page longer than its window, with its foot.
const query = new URLSearchParams(location.search);
const rows = query.get("rows");

if (query.has("foot")) {
  createApp(LongPage).mount("#page");
} else if (rows === null) {
  createApp(EveryPart).mount("#page");
} else {
  performance.mark("mount");
  createApp(LongTable, { total: Number(rows) }).mount("#page");
  // A timer set in a frame runs once that frame is drawn.
  requestAnimationFrame(() => setTimeout(() => performance.measure("first-drawing", "mount")));
}
