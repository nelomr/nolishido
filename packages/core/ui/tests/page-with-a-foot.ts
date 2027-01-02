// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A page with a foot, in the page of a browser, and what is looked at in it.
import { expect } from "vite-plus/test";
import { h, type Ref, ref, type VNode } from "vue";

import { AppButton } from "../src/index.ts";
import PageFoot from "../src/molecules/page-foot.vue";
import { drawn, every, inPage } from "./in-page.ts";

const ACTION = "Show the plan";
export const MORE = "More below";

/** The foot, with what the app has over its button. */
export const footWith = (...over: VNode[]): VNode =>
  h(
    PageFoot,
    { moreLabel: MORE },
    { default: () => [...over, h(AppButton, { label: ACTION, variant: "primary" })] },
  );

/** A page with what `render` gives and then its foot, with `over` in it, at its start. */
export const pageWithAFoot = async (
  render: () => VNode[],
  over: () => VNode[] = () => [],
): Promise<HTMLElement> => {
  window.scrollTo({ top: 0, behavior: "instant" });
  const host = await inPage(() => [...render(), footWith(...over())]);
  await drawn();
  return host;
};

/** A page whose foot comes after what is this high, in px. */
export const longPage = async (height: Ref<number> = ref(1200)): Promise<HTMLElement> =>
  pageWithAFoot(() => [h("div", { style: { height: `${height.value}px` } })]);

const nameOf = (button: Element): string =>
  button.getAttribute("aria-label") ?? button.textContent.trim();

/** The foot of a page, the button of the app in it, and the one that says that there is more. */
export const footParts = (
  host: HTMLElement,
): { foot: HTMLElement; action: HTMLElement; more: HTMLElement } => {
  const buttons = every("button", host);
  expect(buttons.map(nameOf).toSorted()).toEqual([MORE, ACTION].toSorted());
  const [foot, action, more] = [
    host.lastElementChild,
    buttons.find((button) => nameOf(button) === ACTION),
    buttons.find((button) => nameOf(button) === MORE),
  ];
  if (!(foot instanceof HTMLElement) || action === undefined || more === undefined) {
    throw new Error("The page has no foot with its buttons");
  }
  return { foot, action, more };
};

export const isSeen = (element: Element): boolean =>
  element.checkVisibility({ opacityProperty: true, visibilityProperty: true });

export const scrollToEnd = async (): Promise<void> => {
  window.scrollTo({ top: document.documentElement.scrollHeight, behavior: "instant" });
  await drawn();
};
