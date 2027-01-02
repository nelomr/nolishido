// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the theme does not do by itself for who uses the keyboard or a screen reader.

const SEARCH = ".VPLocalSearchBox";
const SEARCH_BUTTON = ".VPNavBarSearchButton";

const focused = (): HTMLElement | null =>
  document.activeElement instanceof HTMLElement ? document.activeElement : null;

const opensSearch = (event: KeyboardEvent): boolean =>
  event.key === "/" || (event.key.toLowerCase() === "k" && (event.ctrlKey || event.metaKey));

/** Once the search is closed with Escape, the focus goes back to where it was opened from. */
export const returnFocusFromSearch = (): void => {
  let from: HTMLElement | null = null;
  const keep = (element: HTMLElement | null): void => {
    if (document.querySelector(SEARCH) === null) {
      from = element;
    }
  };
  const onKey = (event: KeyboardEvent): void => {
    if (opensSearch(event)) {
      keep(focused());
    } else if (event.key === "Escape" && document.querySelector(SEARCH) !== null) {
      const back = from;
      // After the search has gone, and after it has put the focus where it would.
      setTimeout(() => back?.focus(), 100);
    }
  };
  const onClick = (event: Event): void => {
    const target = event.target instanceof Element ? event.target : null;
    const button = target?.closest<HTMLElement>(SEARCH_BUTTON);
    if (button) {
      keep(button);
    }
  };
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("click", onClick, true);
};

const messageNow = (): string => {
  if (document.querySelector(`${SEARCH} .no-results`) !== null) {
    return "No results";
  }
  return document.querySelector("button.copy.copied") === null ? "" : "Copied";
};

/** Says as a status what is only drawn: that nothing was found, and that code was copied. */
export const announceStatus = (): void => {
  const status = document.createElement("div");
  status.className = "guide-status";
  status.setAttribute("role", "status");
  document.body.append(status);
  const say = (): void => {
    const message = messageNow();
    if (status.textContent !== message) {
      status.textContent = message;
    }
  };
  new MutationObserver(say).observe(document.body, {
    subtree: true,
    childList: true,
    attributeFilter: ["class"],
  });
};
