// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// #region app
// #region stylesheet
import "@nolishido/ui/styles.css";
// #endregion stylesheet
import { createApp } from "vue";

import AppWindow from "./app-window.vue";

createApp(AppWindow).mount("#app");
// #endregion app
