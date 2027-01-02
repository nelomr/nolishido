// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The hint of a field that is one press away, as a browser lays it out and takes its keys.
import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, nextTick } from "vue";

import { AppIcon, FieldGrid, FieldRow, TextInput } from "../src/index.ts";
import { EACH_ISOLATE_CUT } from "./each-isolate-cut.ts";
import {
  appStyleFirst,
  every,
  inPage,
  isInside,
  linesOf,
  nth,
  one,
  scrollsSideways,
  usePage,
  windowBox,
  wordsOf,
} from "./in-page.ts";
import { loadPackageFonts } from "./package-fonts.ts";

usePage();

const HELP = "What to write";
const HINT = "As it is written on the card";

const fieldProps = (rest: Record<string, unknown> = {}) => ({
  modelValue: "",
  label: "Name",
  hint: HINT,
  hintLabel: HELP,
  ...rest,
});

/** The parts of the one field with a help that a place holds. */
const partsIn = (host: HTMLElement) => {
  expect(every("button", host)).toHaveLength(1);
  const button = one("button", HTMLButtonElement, host);
  const opens = button.getAttribute("aria-controls") ?? "";
  return {
    host,
    button,
    field: one("input", HTMLInputElement, host),
    help: one(`#${CSS.escape(opens)}`, HTMLElement, host),
  };
};

const helped = async (
  rest: Record<string, unknown> = {},
  box: Readonly<Record<string, string>> = {},
) => partsIn(await inPage(() => h(TextInput, fieldProps(rest)), box));

const isSeen = (element: Element): boolean =>
  element.checkVisibility({ opacityProperty: true, visibilityProperty: true });

/** Waits until an element is seen and has stopped where it goes. */
const settled = async (element: HTMLElement): Promise<void> => {
  await expect
    .poll(() => {
      const { opacity, transform } = getComputedStyle(element);
      return `${isSeen(element)} ${opacity} ${transform}`;
    })
    .toBe("true 1 none");
};

test("Opened and closed", async () => {
  const { button, field, help } = await helped();
  const focused = (): string => {
    if (document.activeElement === button) {
      return "button";
    }
    return document.activeElement === field ? "field" : "elsewhere";
  };
  const now = () => ({
    seen: isSeen(help),
    open: button.getAttribute("aria-expanded"),
    focused: focused(),
  });
  const after = async (act: () => Promise<void>, seen: boolean) => {
    await act();
    await expect.poll(() => isSeen(help)).toBe(seen);
    return now();
  };

  const steps = [
    await after(() => userEvent.click(button), true),
    await after(() => userEvent.keyboard("{Escape}"), false),
    await after(() => userEvent.click(button), true),
    await after(() => userEvent.tab(), false),
  ];

  const opened = { seen: true, open: "true", focused: "button" };
  expect(steps).toEqual([
    opened,
    { seen: false, open: "false", focused: "button" },
    opened,
    { seen: false, open: "false", focused: "field" },
  ]);
});

test("Press, Enter and Space open and close it", async () => {
  const { button } = await helped();
  const told: (string | null)[] = [];
  const tell = async (act: () => Promise<void>): Promise<void> => {
    await act();
    told.push(button.getAttribute("aria-expanded"));
  };

  await tell(() => userEvent.click(button));
  await tell(() => userEvent.click(button));
  await tell(() => userEvent.keyboard("{Enter}"));
  await tell(() => userEvent.keyboard("{Enter}"));
  await tell(() => userEvent.keyboard(" "));
  await tell(() => userEvent.keyboard(" "));

  expect(told).toEqual(["true", "false", "true", "false", "true", "false"]);
});

test("Help opened by a script", async () => {
  const outside = await inPage(() => h("p", "Opening hours"));
  const { button, help } = await helped();

  // As a press that gives no focus by itself, such as a click in WebKit.
  button.click();
  await settled(help);
  const opened = document.activeElement === button;
  await userEvent.click(one("p", HTMLParagraphElement, outside));
  await expect.poll(() => isSeen(help)).toBe(false);

  expect({ opened, afterPressOutside: button.getAttribute("aria-expanded") }).toEqual({
    opened: true,
    afterPressOutside: "false",
  });
});

test("Help that passing over does not open", async () => {
  const { button, help } = await helped();

  await userEvent.hover(button);
  const passedOver = { seen: isSeen(help), open: button.getAttribute("aria-expanded") };
  await userEvent.click(button);
  await settled(help);

  expect(passedOver).toEqual({ seen: false, open: "false" });
});

test("One help at a time", async () => {
  await inPage(() => [
    h(TextInput, fieldProps({ label: "Title" })),
    h(TextInput, fieldProps({ label: "Shelf" })),
  ]);
  expect(every("button")).toHaveLength(2);
  const open = () => every("button").map((button) => button.getAttribute("aria-expanded"));

  await userEvent.click(nth("button", 0));
  const first = open();
  await userEvent.click(nth("button", 1));

  expect({ first, second: open() }).toEqual({
    first: ["true", "false"],
    second: ["false", "true"],
  });
});

test("Help that is pressed stays open", async () => {
  await page.viewport(320, 360);
  const hint = "Three letters and then four figures. ".repeat(40);
  const more = () => [hint, h("a", { href: "#shelves" }, "The shelves")];
  const host = await inPage(() => h(TextInput, fieldProps({ hint }), { hint: more }));
  const { button, help } = partsIn(host);
  const link = one("a", HTMLAnchorElement, host);

  await userEvent.click(button);
  await settled(help);
  await userEvent.click(help);
  const pressed = { seen: isSeen(help), focused: document.activeElement === help };
  await userEvent.keyboard("{ArrowDown}");
  const moved = help.scrollTop > 0;
  link.focus();
  await nextTick();
  const inside = isSeen(link);
  await userEvent.keyboard("{Escape}");
  await expect.poll(() => isSeen(help)).toBe(false);

  expect({ pressed, moved, inside, after: document.activeElement === button }).toEqual({
    pressed: { seen: true, focused: true },
    moved: true,
    inside: true,
    after: true,
  });
});

test("Escape goes no further", async () => {
  let reached = 0;
  const count = (event: KeyboardEvent): void => {
    reached += event.key === "Escape" ? 1 : 0;
  };
  const host = await inPage(() => h("div", { onKeydown: count }, h(TextInput, fieldProps())));
  const { button, help } = partsIn(host);

  await userEvent.click(button);
  await settled(help);
  await userEvent.keyboard("{Escape}");
  const first = { open: button.getAttribute("aria-expanded"), reached };
  await userEvent.keyboard("{Escape}");

  expect({ first, second: reached }).toEqual({ first: { open: "false", reached: 0 }, second: 1 });
});

/** Where a help is with respect to the name of its field. */
const sideOf = (help: Element, name: Element): string => {
  const [box, words] = [help.getBoundingClientRect(), name.getBoundingClientRect()];
  if (box.top >= words.bottom - 0.5) {
    return "under";
  }
  return box.bottom <= words.top + 0.5 ? "over" : "across";
};

/** Whether what a person sees in the middle of an element is the element. */
const isOnTop = (element: Element): boolean => {
  const { left, top, width, height } = element.getBoundingClientRect();
  return element.contains(document.elementFromPoint(left + width / 2, top + height / 2));
};

test("Little room", async () => {
  await page.viewport(320, 360);
  const openedAt = async (edge: "top" | "bottom") => {
    const box = { position: "absolute", [edge]: "0px", left: "0px", width: "320px" };
    const { host, button, help } = await helped({ hint: "a".repeat(1000) }, box);
    const name = one("label", HTMLLabelElement, host);
    await userEvent.click(button);
    await settled(help);
    const { overflowY } = getComputedStyle(help);
    return {
      side: sideOf(help, name),
      broken: linesOf(help) > 1,
      scrolls: help.scrollHeight > help.clientHeight && ["auto", "scroll"].includes(overflowY),
      sideways: help.scrollWidth > help.clientWidth || scrollsSideways(),
      inWindow: isInside(help.getBoundingClientRect(), windowBox()),
      onTop: isOnTop(help),
    };
  };

  const atTheTop = await openedAt("top");
  const atTheFoot = await openedAt("bottom");

  const each = { broken: true, scrolls: true, sideways: false, inWindow: true, onTop: true };
  expect({ atTheTop, atTheFoot }).toEqual({
    atTheTop: { ...each, side: "under" },
    atTheFoot: { ...each, side: "over" },
  });
});

test("Help over the name, as wide as its words", async () => {
  await page.viewport(800, 600);
  const long = "Three letters and then four figures. ".repeat(5);
  const openedIn = async (width: string, hint: string) => {
    const box = { width, "margin-top": "240px" };
    const { host, button, field, help } = await helped({ hint }, box);
    const name = one("label", HTMLLabelElement, host);
    await userEvent.click(button);
    await settled(help);
    const bounds = help.getBoundingClientRect();
    return {
      side: sideOf(help, name),
      fromTheField: Math.round(bounds.left - field.getBoundingClientRect().left),
      width: bounds.width,
      words: wordsOf(help).width,
    };
  };
  const most = 20 * Number.parseFloat(getComputedStyle(document.documentElement).fontSize);

  const short = await openedIn("600px", "Three letters");
  const wide = await openedIn("600px", long);
  const narrow = await openedIn("200px", long);

  const placed = { side: "over", fromTheField: 0 };
  expect({
    short: {
      side: short.side,
      fromTheField: short.fromTheField,
      // No wider than its words and what it keeps at their sides.
      hugs: short.width <= short.words + 26,
    },
    wide: { side: wide.side, fromTheField: wide.fromTheField, width: Math.round(wide.width) },
    narrow: {
      side: narrow.side,
      fromTheField: narrow.fromTheField,
      width: Math.round(narrow.width),
    },
  }).toEqual({
    short: { ...placed, hugs: true },
    wide: { ...placed, width: most },
    narrow: { ...placed, width: 200 },
  });
});

test("Help of a field named by its row", async () => {
  await page.viewport(800, 600);
  const rest = { label: undefined };
  const host = await inPage(
    () =>
      h(
        "dl",
        h(
          FieldRow,
          { label: "Copies" },
          {
            default: ({ labelId }: { labelId: string }) =>
              h(TextInput, fieldProps({ ...rest, labelledBy: labelId })),
          },
        ),
      ),
    { width: "600px", "margin-top": "120px" },
  );
  const { button, field, help } = partsIn(host);
  const [box, line] = [button.getBoundingClientRect(), field.getBoundingClientRect()];
  const middle = box.top + box.height / 2;
  const describedBy = (button.getAttribute("aria-describedby") ?? "")
    .split(" ")
    .map((id) => document.getElementById(id)?.textContent.trim());

  await userEvent.click(button);
  await settled(help);

  expect({
    afterTheField: box.left >= line.right,
    onItsLine: middle > line.top && middle < line.bottom,
    describedBy,
    inWindow: isInside(help.getBoundingClientRect(), windowBox()),
  }).toEqual({ afterTheField: true, onItsLine: true, describedBy: ["Copies"], inWindow: true });
});

test("Button after the name", async () => {
  await page.viewport(800, 600);
  const icon = await inPage(() => h(AppIcon, { name: "info", size: 16 }));
  const host = await inPage(() => h(TextInput, fieldProps()), { width: "400px" });
  const { button } = partsIn(host);
  const name = wordsOf(one("label", HTMLLabelElement, host));
  const box = button.getBoundingClientRect();
  const drawing = button.querySelector("svg");
  const middle = name.top + name.height / 2;

  expect({
    button: [box.width, box.height],
    icon: drawing && [
      drawing.getBoundingClientRect().width,
      drawing.getBoundingClientRect().height,
    ],
    info: drawing?.innerHTML === one("svg", SVGSVGElement, icon).innerHTML,
    apart: Math.round(box.left - name.right),
    onTheLine: middle > box.top && middle < box.bottom,
  }).toEqual({ button: [24, 24], icon: [16, 16], info: true, apart: 4, onTheLine: true });
});

test("Ring of the button beside the name", async () => {
  await page.viewport(800, 600);
  const { host, button } = await helped({}, { width: "400px" });
  const name = wordsOf(one("label", HTMLLabelElement, host));

  // A window that is not in use shows no ring in WebKit, so its width is taken from its token.
  await userEvent.tab();
  const style = getComputedStyle(button);
  const width = Number.parseFloat(style.getPropertyValue("--focus-ring-width"));
  const ring = button.getBoundingClientRect().left - Number.parseFloat(style.outlineOffset) - width;

  expect({
    focused: document.activeElement === button,
    touchesTheName: ring - name.right < 1,
  }).toEqual({ focused: true, touchesTheName: false });
});

/** The rules that the sheets of the page give for forced colours only. */
const forcedRules = (rules: CSSRuleList, forced: boolean): CSSStyleRule[] =>
  [...rules].flatMap((rule) => {
    if (rule instanceof CSSStyleRule) {
      return forced ? [rule] : [];
    }
    if (rule instanceof CSSMediaRule) {
      const inForced = forced || rule.conditionText.includes("forced-colors: active");
      return forcedRules(rule.cssRules, inForced);
    }
    return rule instanceof CSSGroupingRule ? forcedRules(rule.cssRules, forced) : [];
  });

test("Button with an edge in forced colours", async () => {
  const { button } = await helped();
  const { borderTopStyle, borderTopWidth } = getComputedStyle(button);
  // An edge that is always there, even transparent, is shown by forced colours.
  const always = borderTopStyle !== "none" && Number.parseFloat(borderTopWidth) > 0;
  const onlyThere = [...document.styleSheets]
    .flatMap((sheet) => forcedRules(sheet.cssRules, false))
    .filter((rule) => button.matches(rule.selectorText))
    .some((rule) => /(?:border|outline):/.test(rule.style.cssText));

  expect(always || onlyThere).toBe(true);
});

test("Help beside a field with no help", async () => {
  await page.viewport(800, 600);
  const host = await inPage(
    () =>
      h(FieldGrid, null, {
        default: () => [
          h(TextInput, fieldProps({ label: "Title" })),
          h(TextInput, { modelValue: "", label: "Shelf" }),
        ],
      }),
    { width: "600px" },
  );
  const [first, second] = every("input", host).map((field) => field.getBoundingClientRect());
  const [name, plainName] = every("label", host).map((label) => wordsOf(label).top);

  expect({
    buttons: every("button", host).length,
    beside: first !== undefined && second !== undefined && second.left >= first.right,
    apart: (second?.top ?? Number.NaN) - (first?.top ?? Number.NaN),
    namesApart: Math.round((plainName ?? Number.NaN) - (name ?? Number.NaN)),
  }).toEqual({ buttons: 1, beside: true, apart: 0, namesApart: 0 });
});

test("Name of two lines", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);
  const rest = { label: "How many copies to borrow from this branch", labelAfter: "(optional)" };
  const { host, button } = await helped(rest, { width: "120px" });
  const name = one("label", HTMLLabelElement, host);
  const last = every("bdi", name).find((held) => held.textContent === rest.labelAfter) ?? name;
  const severalLines = linesOf(name) > 1;
  /** At how many widths from 120 to 420 px the button is not in its place. */
  const atEachWidth = () => {
    const wrong = { offItsLine: 0, notFourPxAfterIt: 0, outOfTheField: 0 };
    for (let width = 120; width <= 420; width += 1) {
      host.style.setProperty("width", `${width}px`);
      const box = button.getBoundingClientRect();
      const words = wordsOf(last);
      const field = host.getBoundingClientRect();
      const middle = box.top + box.height / 2;
      wrong.offItsLine += Number(middle <= words.top || middle >= words.bottom);
      wrong.notFourPxAfterIt += Number(Math.abs(box.left - words.right - 4) > 0.5);
      wrong.outOfTheField += Number(box.left < field.left - 0.5 || box.right > field.right + 0.5);
    }
    return wrong;
  };

  const asItIs = atEachWidth();
  appStyleFirst(EACH_ISOLATE_CUT);
  const cut = atEachWidth();

  const none = { offItsLine: 0, notFourPxAfterIt: 0, outOfTheField: 0 };
  expect({ severalLines, asItIs, cut }).toEqual({ severalLines: true, asItIs: none, cut: none });
});
