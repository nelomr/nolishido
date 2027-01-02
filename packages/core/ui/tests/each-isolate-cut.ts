// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** An app that makes each isolated text a box that is cut, with the room that its tall letters need. */
export const EACH_ISOLATE_CUT = `
  @layer nolishido.tokens, nolishido.base, nolishido.components;
  @layer nolishido.base {
    :where(bdi) {
      --room-over: 0.14em;
      display: inline-block;
      max-width: 100%;
      padding-block-start: var(--room-over);
      margin-block-start: calc(var(--room-over) * -1);
      overflow-y: clip;
      text-align: -webkit-match-parent;
      text-align: match-parent;
      vertical-align: top;
    }
  }
`;
