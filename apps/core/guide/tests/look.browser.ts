// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The look of the built guide, served with its headers and read in frames. Its colours are compared
// with the two sheets that give them: the one of the look, and the one of the package.
import { afterEach, expect, test, vi } from "vite-plus/test";
import { commands } from "vite-plus/test/browser";

import repositoryManifest from "../../../../package.json";

import packageTokens from "../../../../packages/core/ui/src/styles/tokens.css?raw";
import look from "../.vitepress/theme/identity.css?raw";

const WIDTHS = [1440, 800, 390, 320];
/** From this width on, the menu is beside the text. */
const MENU_BESIDE = 960;

const frames: HTMLIFrameElement[] = [];

afterEach(() => {
  for (const frame of frames.splice(0)) {
    frame.remove();
  }
});

type View = Window & typeof globalThis;

const openPage = async (path: string, width: number): Promise<View> => {
  const frame = document.createElement("iframe");
  frame.style.cssText = `width: ${width}px; height: 900px; border: 0`;
  const loaded = new Promise((resolve) => frame.addEventListener("load", resolve, { once: true }));
  frame.src = path;
  frames.push(frame);
  document.body.append(frame);
  await loaded;
  const view = frame.contentDocument?.defaultView;
  if (!view) {
    throw new Error(`${path} has no window`);
  }
  await vi.waitFor(
    () => {
      if (!("__vue_app__" in (view.document.querySelector("#app") ?? {}))) {
        throw new Error(`${path} has not started`);
      }
    },
    { timeout: 5000 },
  );
  await view.document.fonts.ready;
  return view;
};

const one = (view: View, selector: string): Element => {
  const found = view.document.querySelector(selector);
  if (found === null) {
    throw new Error(`no ${selector}`);
  }
  return found;
};

/** The value that the first rule of a sheet that declares the token gives it. */
const valueIn = (css: string, token: string): string =>
  new RegExp(`${token}:\\s*([^;]+);`).exec(css)?.[1]?.trim() ?? `no ${token}`;

/** A hex colour as a browser tells a computed one. */
const asComputed = (hex: string): string =>
  `rgb(${[1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16)).join(", ")})`;

const colourOf = (view: View, selector: string, property: "color" | "background-color"): string =>
  view.getComputedStyle(one(view, selector)).getPropertyValue(property);

const isDrawn = async (view: View, address: string): Promise<boolean> => {
  const picture = new view.Image();
  picture.src = address;
  await picture.decode();
  return picture.naturalWidth > 0;
};

/** The menu, a link and the two pictures. */
const identityOf = async (view: View) => ({
  menu: colourOf(view, ".VPSidebar", "background-color"),
  link: colourOf(view, ".vp-doc p a", "color"),
  mark: await isDrawn(view, one(view, ".VPNavBarTitle img").getAttribute("src") ?? ""),
  favicon: await isDrawn(view, one(view, 'link[rel="icon"]').getAttribute("href") ?? ""),
});

const startOf = (view: View, selector: string): number =>
  Math.round(one(view, selector).getBoundingClientRect().left);

/** Where search, text and foot begin. The search is on that line only beside the menu. */
const startsOf = (view: View, width: number) => {
  const text = startOf(view, ".vp-doc h1");
  return {
    text,
    foot: startOf(view, ".VPFooter .message a"),
    search: width >= MENU_BESIDE ? startOf(view, ".VPNavBarSearch button") : text,
  };
};

/** The name, with nothing cut off it and nothing over either of its ends. */
const nameOf = (view: View) => {
  const title = one(view, ".VPNavBarTitle .title");
  const name = view.document.createRange();
  name.selectNodeContents(title);
  const box = name.getBoundingClientRect();
  const middle = box.top + box.height / 2;
  return {
    text: title.textContent.trim(),
    cut: title.scrollWidth > title.clientWidth || box.right > view.innerWidth,
    covered: [box.left + 1, box.right - 1].some(
      (x) => !title.contains(view.document.elementFromPoint(x, middle)),
    ),
  };
};

const overlap = (a: DOMRect, b: DOMRect): boolean =>
  a.left < b.right - 0.5 &&
  b.left < a.right - 0.5 &&
  a.top < b.bottom - 0.5 &&
  b.top < a.bottom - 0.5;

/** The letters of a line that are in sight in its box, which is what a button could cover. */
const inSight = (view: View, line: Element, box: DOMRect): DOMRect[] => {
  const letters = view.document.createRange();
  letters.selectNodeContents(line);
  return Array.from(letters.getClientRects(), (rect) => {
    const left = Math.max(rect.left, box.left);
    return new view.DOMRect(left, rect.top, Math.min(rect.right, box.right) - left, rect.height);
  }).filter((rect) => rect.width > 0);
};

/** Each line of code that its button to copy lies over, or the block that has none of the two. */
const coveredCode = (view: View): string[] =>
  Array.from(view.document.querySelectorAll('.vp-doc div[class*="language-"]')).flatMap((block) => {
    const button = block.querySelector("button.copy")?.getBoundingClientRect();
    const box = block.querySelector("pre")?.getBoundingClientRect();
    if (button === undefined || box === undefined) {
      return ["a block with no button or no code"];
    }
    return Array.from(block.querySelectorAll(".line"))
      .filter((line) => inSight(view, line, box).some((rect) => overlap(rect, button)))
      .map((line) => line.textContent);
  });

test("Reader opens the guide at its address", async () => {
  const seen = [];
  for (const width of WIDTHS) {
    // The longest page, which has the longest lines of code.
    const app = await openPage("/app", width);
    const identity = await identityOf(app);
    const starts = startsOf(app, width);
    seen.push({ width, ...identity, starts, name: nameOf(app), covered: coveredCode(app) });
  }

  const name = `Nolishido Core Version ${repositoryManifest.version}`;
  expect(seen).toEqual(
    seen.map(({ width, starts }) => ({
      width,
      menu: asComputed(valueIn(look, "--color-sidebar")),
      link: asComputed(valueIn(look, "--color-accent")),
      mark: true,
      favicon: true,
      starts: { text: starts.text, foot: starts.text, search: starts.text },
      name: { text: name, cut: false, covered: false },
      covered: [],
    })),
  );
});

/** The rule of the root of the look, which has its own values. */
const lookRoot = /:root\s*\{[^}]*\}/.exec(look)?.[0] ?? "";
/** The tokens of the package that the look sets to its own values on the root. */
const shared = Array.from(packageTokens.matchAll(/(--[\w-]+):/g), ([, token = ""]) => token).filter(
  (token) => lookRoot.includes(`${token}:`),
);

/** Those tokens as an example gets them, and the ground of its button. */
const exampleOf = (view: View) => {
  const style = view.getComputedStyle(one(view, ".vp-raw > *"));
  return {
    values: shared.map((token) => [token, style.getPropertyValue(token).trim()]),
    button: colourOf(view, ".vp-raw button.app-button", "background-color"),
  };
};

test("Package changes a colour", async () => {
  const seen = [];
  for (const width of WIDTHS) {
    seen.push(exampleOf(await openPage("/components", width)));
  }

  expect(seen).toEqual(
    WIDTHS.map(() => ({
      values: shared.map((token) => [token, valueIn(packageTokens, token)]),
      button: asComputed(valueIn(packageTokens, "--color-accent")),
    })),
  );
  // The nine colours and the line of a title, without which the comparison above says nothing.
  expect(shared).toHaveLength(10);
});

/** Relative luminance of a computed `rgb()` colour. */
const lightOf = (colour: string): number => {
  const [red = 0, green = 0, blue = 0] = Array.from(colour.matchAll(/[\d.]+/g), ([part]) => {
    const value = Number(part) / 255;
    return value <= 0.040_45 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};

const contrast = (one: string, other: string): number => {
  const [low = 0, high = 0] = [lightOf(one), lightOf(other)].toSorted((a, b) => a - b);
  return (high + 0.05) / (low + 0.05);
};

/** Where the middle of an element of a frame is in the window, which is where a pointer moves. */
const inWindow = (element: Element): { x: number; y: number } => {
  const box = element.getBoundingClientRect();
  let x = box.left + box.width / 2;
  let y = box.top + box.height / 2;
  let frame = element.ownerDocument.defaultView?.frameElement;
  while (frame) {
    const outer = frame.getBoundingClientRect();
    const scale = outer.width / frame.clientWidth;
    x = outer.left + x * scale;
    y = outer.top + y * scale;
    frame = frame.ownerDocument.defaultView?.frameElement;
  }
  return { x, y };
};

test("Reader points at a page of the menu", async () => {
  const view = await openPage("/app", 1440);
  // At the corner of the window, so that the item is in sight of the pointer.
  const holder = view.frameElement;
  holder?.setAttribute(
    "style",
    `${holder.getAttribute("style")}; position: fixed; top: 0; left: 0`,
  );
  const link = one(view, ".VPSidebar .VPSidebarItem:not(.is-active) > .item > .link");
  const { x, y } = inWindow(link);
  await commands.moveTo(x, y);
  await vi.waitFor(() => {
    expect(link.matches(":hover")).toBe(true);
    // The colours have arrived.
    expect(view.document.getAnimations()).toEqual([]);
  });

  const words = one(view, ".VPSidebar .VPSidebarItem:not(.is-active) > .item > .link > .text");
  const reads = contrast(
    view.getComputedStyle(words).color,
    view.getComputedStyle(link).backgroundColor,
  );
  await commands.moveTo(0, 0);

  expect(reads).toBeGreaterThanOrEqual(4.5);
});

/** Where the menu begins and how wide it is. */
const menuOf = (view: View) => {
  const box = one(view, ".VPSidebar").getBoundingClientRect();
  return { left: Math.round(box.left), width: Math.round(box.width) };
};

test("Reader opens the guide in a wide window", async () => {
  const usual = menuOf(await openPage("/app", 1440));
  const wide = menuOf(await openPage("/app", 1920));

  expect(wide).toEqual({ left: 0, width: usual.width });
});
