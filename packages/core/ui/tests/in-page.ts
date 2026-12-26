// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Components mounted in the page of a browser, with the styles of the package, and what is measured
// of them there.
import { afterEach, beforeEach, expect, vi } from "vite-plus/test";
import { createApp, type VNode } from "vue";

import "../src/styles/styles.css";

const added: (() => void)[] = [];

/** `userEvent` moves the clock itself; frames and `performance.now` stay as they are. */
export const usePage = (): void => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  });
  afterEach(() => {
    for (const remove of added.splice(0)) {
      remove();
    }
    vi.useRealTimers();
  });
};

/** What `render` gives, in a box of the page with the CSS properties given. */
export const inPage = async (
  render: () => VNode | VNode[],
  box: Readonly<Record<string, string>> = {},
): Promise<HTMLElement> => {
  const host = document.createElement("div");
  for (const [property, value] of Object.entries(box)) {
    host.style.setProperty(property, value);
  }
  document.body.append(host);
  const app = createApp({ render });
  app.mount(host);
  added.push(() => {
    app.unmount();
    host.remove();
  });
  await document.fonts.ready;
  return host;
};

/** A style of the app, before every style of the package in the page. */
export const appStyleFirst = (rules: string): void => {
  const style = document.createElement("style");
  style.textContent = rules;
  document.head.prepend(style);
  added.push(() => style.remove());
};

export const one = <Found extends Element>(
  selector: string,
  kind: new () => Found,
  within: ParentNode = document,
): Found => {
  const found = within.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`Nothing in the page is ${selector}`);
  }
  return found;
};

export const every = (selector: string, within: ParentNode = document): HTMLElement[] =>
  [...within.querySelectorAll(selector)].filter((found) => found instanceof HTMLElement);

/** The element of those that match which is at `index`, counting from 0. */
export const nth = (selector: string, index: number): HTMLElement => {
  const found = every(selector)[index];
  if (found === undefined) {
    throw new Error(`The page has no ${selector} number ${index + 1}`);
  }
  return found;
};

/** How many lines the text of an element takes. */
export const linesOf = (element: Element): number => {
  const range = document.createRange();
  range.selectNodeContents(element);
  return new Set([...range.getClientRects()].map(({ top }) => Math.round(top))).size;
};

/** The box of the words of an element, which can be narrower than the element. */
export const wordsOf = (element: Element): DOMRect => {
  const range = document.createRange();
  range.selectNodeContents(element);
  return range.getBoundingClientRect();
};

/** The open list, once it has stopped where it goes. */
export const settledList = async (): Promise<HTMLElement> => {
  await expect
    .poll(() => {
      const list = document.querySelector('[role="listbox"]');
      if (list === null) {
        return "no list";
      }
      const { opacity, transform } = getComputedStyle(list);
      return `${opacity} ${transform}`;
    })
    .toBe("1 none");
  return one('[role="listbox"]', HTMLElement);
};

/** Whether a box is inside another one, with half a pixel for the rounding of a browser. */
export const isInside = (inner: DOMRect, outer: DOMRect): boolean =>
  inner.top >= outer.top - 0.5 &&
  inner.left >= outer.left - 0.5 &&
  inner.bottom <= outer.bottom + 0.5 &&
  inner.right <= outer.right + 0.5;

export const windowBox = (): DOMRect =>
  new DOMRect(0, 0, document.documentElement.clientWidth, document.documentElement.clientHeight);

export const scrollsSideways = (): boolean =>
  document.documentElement.scrollWidth > document.documentElement.clientWidth;
