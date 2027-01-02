// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The hint of a field that is one press away, as a browser lays it out and takes its keys.
import { expect, onTestFinished, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, nextTick, type VNode } from "vue";

import { AppButton, AppIcon, FieldGrid, FieldRow, TextInput } from "../src/index.ts";
import { EACH_ISOLATE_CUT } from "./each-isolate-cut.ts";
import {
  appStyleFirst,
  boxesAfter,
  every,
  inPage,
  isInside,
  isInWindow,
  linesOf,
  nth,
  one,
  passes,
  scrollsSideways,
  stateOf,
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

test("Pointer that rests, and pointer that passes", async () => {
  const { button, help } = await helped();
  const now = () => stateOf(button, help);

  await userEvent.hover(button);
  await passes(100);
  await userEvent.unhover(button);
  await passes(1000);
  const passedOver = now();
  await userEvent.hover(button);
  await passes(119);
  const at119 = now();
  await passes(1);
  const at120 = now();
  await passes(80);
  await userEvent.hover(help);
  await passes(1000);
  const onTheHint = now();
  await userEvent.unhover(help);
  await passes(299);
  const goneFor299 = now();
  await passes(1);
  const goneFor300 = now();

  expect({ passedOver, at119, at120, onTheHint, goneFor299, goneFor300 }).toEqual({
    passedOver: "closed",
    at119: "closed",
    at120: "open",
    onTheHint: "open",
    goneFor299: "open",
    goneFor300: "closed",
  });
});

test("Pointer that leaves after a press", async () => {
  const { button, help } = await helped();
  const now = () => stateOf(button, help);

  await userEvent.hover(button);
  await passes(120);
  const byThePointer = now();
  await userEvent.click(button);
  await passes(0);
  const pressed = now();
  await userEvent.unhover(button);
  await passes(1000);
  const left = now();
  await userEvent.click(button);
  await passes(1000);
  const pressedAgain = now();

  expect({ byThePointer, pressed, left, pressedAgain }).toEqual({
    byThePointer: "open",
    pressed: "open",
    left: "open",
    pressedAgain: "closed",
  });
});

test("Pointer that opens a help closes the pressed one", async () => {
  await inPage(() => [
    h(TextInput, fieldProps({ label: "Title" })),
    h(TextInput, fieldProps({ label: "Shelf" })),
  ]);
  expect(every("button")).toHaveLength(2);
  const open = () => every("button").map((button) => button.getAttribute("aria-expanded"));

  await userEvent.click(nth("button", 0));
  await userEvent.unhover(nth("button", 0));
  await passes(1000);
  const pressed = open();
  await userEvent.hover(nth("button", 1));
  await passes(120);

  expect({ pressed, pointed: open() }).toEqual({
    pressed: ["true", "false"],
    pointed: ["false", "true"],
  });
});

test("Focus alone opens nothing", async () => {
  const { button, help } = await helped();

  await userEvent.tab();
  await passes(1000);

  expect({
    focused: document.activeElement === button,
    help: stateOf(button, help),
  }).toEqual({ focused: true, help: "closed" });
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

/** Where a help is with respect to its button and its field. */
const placeOf = (help: Element, button: Element, field: Element): string => {
  const [box, near, written] = [help, button, field].map((part) => part.getBoundingClientRect());
  if (box === undefined || near === undefined || written === undefined) {
    return "nowhere";
  }
  if (box.top >= written.bottom - 0.5) {
    return "under the field";
  }
  const beside = box.left >= near.right - 0.5 && box.top < near.bottom && box.bottom > near.top;
  return beside ? "beside the button" : "elsewhere";
};

const overlaps = (one: Element, other: Element): boolean => {
  const [box, written] = [one.getBoundingClientRect(), other.getBoundingClientRect()];
  return (
    box.left < written.right - 0.5 &&
    box.right > written.left + 0.5 &&
    box.top < written.bottom - 0.5 &&
    box.bottom > written.top + 0.5
  );
};

/** A field that a text of the screen names, so that its button is after its box. */
const namedOutside = (hint: string) => () => [
  h("span", { id: "name-of-the-code" }, "Code"),
  h(TextInput, fieldProps({ label: undefined, labelledBy: "name-of-the-code", hint })),
  h("p", "Opening hours"),
];

const LONG_HINT = "Three letters and then four figures. ".repeat(5);

test("Beside its button or under its field", async () => {
  await page.viewport(1200, 600);
  const openedIn = async (width: string, hint: string) => {
    const host = await inPage(namedOutside(hint), { width });
    const { button, field, help } = partsIn(host);
    const free = host.getBoundingClientRect().right - button.getBoundingClientRect().right;
    const others = every("*", host).filter((element) => !help.contains(element));

    const moved = await boxesAfter(others, async () => {
      await userEvent.click(button);
      await settled(help);
    });

    const box = help.getBoundingClientRect();
    return {
      free,
      place: placeOf(help, button, field),
      overTheField: overlaps(help, field),
      inWindow: isInWindow(help),
      width: Math.round(box.width),
      fromTheColumn: Math.round(box.left - host.getBoundingClientRect().left),
      moved,
    };
  };

  /** In a row with a button, whose value is narrower than what the row has left. */
  const openedInARow = async (width: string) => {
    appStyleFirst(".narrow-values { --field-row-value-width: 20rem; }");
    const field = ({ labelId }: { labelId: string }) =>
      h(
        TextInput,
        fieldProps({ label: undefined, labelledBy: labelId, size: "short", hint: LONG_HINT }),
      );
    const action = () => h(AppButton, { label: "Clear", variant: "quiet" });
    const row = () => h(FieldRow, { label: "Code" }, { default: field, action });
    const host = await inPage(() => h("dl", { class: "narrow-values" }, row()), { width });
    const button = one("input + button, input ~ * button", HTMLButtonElement, host);
    const help = one(`#${CSS.escape(button.getAttribute("aria-controls") ?? "")}`, HTMLElement);
    await userEvent.click(button);
    await settled(help);
    const actions = every("button", host).filter((other) => other.textContent.trim() === "Clear");
    return {
      place: placeOf(help, button, one("input", HTMLInputElement, host)),
      buttonsOfTheRow: actions.length,
      overThem: actions.some((other) => overlaps(help, other)),
    };
  };

  const wide = await openedIn("64rem", LONG_HINT);
  const narrow = await openedIn("20rem", HINT);
  const wideRow = await openedInARow("60rem");
  const narrowRow = await openedInARow("20rem");

  const still = { overTheField: false, inWindow: true, moved: [] };
  expect({
    wide: {
      roomAfterTheButton: wide.free >= 512,
      place: wide.place,
      overTheField: wide.overTheField,
      inWindow: wide.inWindow,
      moved: wide.moved,
    },
    narrow: {
      place: narrow.place,
      overTheField: narrow.overTheField,
      inWindow: narrow.inWindow,
      width: narrow.width,
      fromTheColumn: narrow.fromTheColumn,
      moved: narrow.moved,
    },
  }).toEqual({
    wide: { roomAfterTheButton: true, place: "beside the button", ...still },
    narrow: { place: "under the field", width: 320, fromTheColumn: 0, ...still },
  });
  // What is free is that of the column of the value, so a help never covers the buttons of its row.
  const underTheField = { place: "under the field", buttonsOfTheRow: 1, overThem: false };
  expect({ wideRow, narrowRow }).toEqual({ wideRow: underTheField, narrowRow: underTheField });
});

test("Help under its field or beside its button, as wide as its words", async () => {
  // High enough that each field of the five has room under it.
  await page.viewport(1200, 900);
  const openedIn = async (render: () => VNode | VNode[], box: Record<string, string>) => {
    const { button, field, help } = partsIn(await inPage(render, box));
    await userEvent.click(button);
    await settled(help);
    return {
      place: placeOf(help, button, field),
      overTheField: overlaps(help, field),
      width: Math.round(help.getBoundingClientRect().width),
      // No wider than its words and what it keeps at their sides.
      hugs: help.getBoundingClientRect().width <= wordsOf(help).width + 26,
    };
  };
  /** A field with its name over it, and its button after that name. */
  const underItsName = (width: string, hint: string) =>
    openedIn(() => h(TextInput, fieldProps({ hint })), { width, "margin-top": "40px" });
  const afterItsBox = (hint: string) => openedIn(namedOutside(hint), { width: "64rem" });
  const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);

  const short = await underItsName("600px", "Three letters");
  const long = await underItsName("600px", LONG_HINT);
  const narrow = await underItsName("200px", LONG_HINT);
  const shortBeside = await afterItsBox("Three letters");
  const longBeside = await afterItsBox(LONG_HINT);

  const under = { place: "under the field", overTheField: false };
  const beside = { place: "beside the button", overTheField: false };
  const placed = ({ place, overTheField }: { place: string; overTheField: boolean }) => ({
    place,
    overTheField,
  });
  expect({
    short: { ...placed(short), hugs: short.hugs },
    long: { ...placed(long), width: long.width },
    narrow: { ...placed(narrow), width: narrow.width },
    shortBeside: { ...placed(shortBeside), hugs: shortBeside.hugs },
    longBeside: { ...placed(longBeside), width: longBeside.width },
  }).toEqual({
    short: { ...under, hugs: true },
    long: { ...under, width: 20 * rem },
    narrow: { ...under, width: 200 },
    shortBeside: { ...beside, hugs: true },
    longBeside: { ...beside, width: 30 * rem },
  });
});

test("Help that covers nothing of its row", async () => {
  await page.viewport(320, 600);
  appStyleFirst(".stepped { --field-row-step: 2.5rem; }");
  const value = ({ labelId }: { labelId: string }) =>
    h(TextInput, fieldProps({ label: undefined, labelledBy: labelId, size: "short" }));
  const action = () => h(AppButton, { label: "Cancel", variant: "quiet" });
  const row = () => h(FieldRow, { label: "Room" }, { default: value, action });
  // A narrow row at the foot of the window, where no help fits under it.
  const host = await inPage(() => h("dl", { class: "stepped" }, row()), {
    position: "absolute",
    bottom: "0px",
    left: "16px",
    width: "288px",
  });
  const button = one("input ~ * button, input ~ button", HTMLButtonElement, host);
  const help = one(`#${CSS.escape(button.getAttribute("aria-controls") ?? "")}`, HTMLElement, host);
  await userEvent.click(button);
  await settled(help);
  const cancel = every("button", host).filter((other) => other.textContent.trim() === "Cancel");
  const ofTheRow = {
    name: one("dt", HTMLElement, host),
    cancel: cancel[0] ?? host,
    box: one("input", HTMLInputElement, host),
    helpButton: button,
    row: one(".field-row", HTMLElement, host),
  };

  expect({
    buttonsOfTheRow: cancel.length,
    covers: Object.entries(ofTheRow)
      .filter(([, part]) => overlaps(help, part))
      .map(([name]) => name),
    inWindow: isInWindow(help),
  }).toEqual({ buttonsOfTheRow: 1, covers: [], inWindow: true });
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

test("Help over its field, as wide as its words", async () => {
  await page.viewport(800, 600);
  /** A help opened at the foot of the window, in a column 20rem wide. */
  const openedWith = async (hint: string) => {
    const atTheFoot = { position: "absolute", bottom: "0px", left: "16px", width: "20rem" };
    const { button, field, help } = await helped({ hint }, atTheFoot);
    await userEvent.click(button);
    await settled(help);
    const box = help.getBoundingClientRect();
    return {
      over: box.bottom <= field.getBoundingClientRect().top + 0.5,
      inWindow: isInWindow(help),
      lines: linesOf(help),
      // No wider than its words and what it keeps at their sides.
      hugs: box.width <= wordsOf(help).width + 26,
      width: Math.round(box.width),
    };
  };

  const few = await openedWith("Three short words");
  const many = await openedWith(LONG_HINT);

  expect({
    few: { over: few.over, inWindow: few.inWindow, lines: few.lines, hugs: few.hugs },
    many: { over: many.over, inWindow: many.inWindow, width: many.width },
  }).toEqual({
    few: { over: true, inWindow: true, lines: 1, hugs: true },
    // Its words ask for more than the column, and it takes no more than the column.
    many: { over: true, inWindow: true, width: 320 },
  });
});

test("Sign of a help with larger text", async () => {
  await page.viewport(800, 600);
  const { button } = await helped({}, { width: "20rem" });
  const sign = one("svg", SVGSVGElement, button);
  const measured = () => {
    const drawn = sign.getBoundingClientRect();
    return {
      sign: [drawn.width, drawn.height].map((side) => Math.round(side)),
      inItsButton: isInside(drawn, button.getBoundingClientRect()),
    };
  };

  const asItIs = measured();
  appStyleFirst(":root { font-size: 200%; }");
  const larger = measured();

  expect({ asItIs, larger }).toEqual({
    asItIs: { sign: [16, 16], inItsButton: true },
    larger: { sign: [32, 32], inItsButton: true },
  });
});

/** What a button with a help opens. */
const openedBy = (button: Element): HTMLElement =>
  one(`#${CSS.escape(button.getAttribute("aria-controls") ?? "")}`, HTMLElement);

test("Pointer that leaves a hint in use", async () => {
  // With room between the two fields, the help of the first does not cover the second.
  await inPage(() => [
    h(TextInput, fieldProps({ label: "Title" })),
    h("div", { style: { height: "120px" } }),
    h(TextInput, fieldProps({ label: "Shelf" })),
  ]);
  expect(every("button")).toHaveLength(2);
  const now = () => every("button").map((button) => stateOf(button, openedBy(button)));

  await userEvent.hover(nth("button", 0));
  await passes(120);
  const byThePointer = now();
  const words = one("bdi", HTMLElement, openedBy(nth("button", 0)));
  await userEvent.click(words);
  await userEvent.unhover(words);
  await passes(1000);
  const left = now();
  await userEvent.hover(nth("button", 1));
  await passes(119);
  const at119 = now();
  await passes(1);
  const at120 = now();

  expect({ byThePointer, left, at119, at120 }).toEqual({
    byThePointer: ["open", "closed"],
    left: ["open", "closed"],
    at119: ["open", "closed"],
    at120: ["closed", "open"],
  });
});

test("Help under its field, by the width of its row", async () => {
  await page.viewport(800, 600);
  appStyleFirst(".names-of-an-app { --field-row-name-width: 8.5rem; }");
  const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  /** The help of a field that takes all of its place, in a row with a button, in a list this wide. */
  const openedIn = async (list: string, hint: string) => {
    const field = ({ labelId }: { labelId: string }) =>
      h(TextInput, fieldProps({ label: undefined, labelledBy: labelId, hint }));
    const action = () => h(AppButton, { label: "Change", variant: "quiet" });
    const row = () => h(FieldRow, { label: "Code" }, { default: field, action });
    const host = await inPage(() => h("dl", { class: "names-of-an-app" }, row()), { width: list });
    const button = one("input ~ * button, input ~ button", HTMLButtonElement, host);
    const help = openedBy(button);
    await userEvent.click(button);
    await settled(help);
    const widthOf = (selector: string): number =>
      one(selector, HTMLElement, host).getBoundingClientRect().width;
    return {
      place: placeOf(help, button, one("input", HTMLInputElement, host)),
      width: Math.round(help.getBoundingClientRect().width),
      lines: linesOf(help),
      // No wider than its words and what it keeps at their sides.
      hugs: help.getBoundingClientRect().width <= wordsOf(help).width + 26,
      placeInRem: Math.round((widthOf(".field-row__value") / rem) * 10) / 10,
      row: Math.round(widthOf(".field-row")),
    };
  };
  const of180 = LONG_HINT.slice(0, 180);

  const long = await openedIn("40rem", of180);
  const short = await openedIn("40rem", "Three short words");
  const inANarrowRow = await openedIn("27rem", of180);

  const under = "under the field";
  expect({
    long: { place: long.place, placeInRem: long.placeInRem, width: long.width },
    short: { place: short.place, lines: short.lines, hugs: short.hugs },
    inANarrowRow: { place: inANarrowRow.place, width: inANarrowRow.width },
  }).toEqual({
    long: { place: under, placeInRem: 24.9, width: 20 * rem },
    short: { place: under, lines: 1, hugs: true },
    inANarrowRow: { place: under, width: inANarrowRow.row },
  });
});

/** Where a help is in a page from right to left, where beside is at the left of the button. */
const placeFromRightToLeft = (help: Element, button: Element, field: Element): string => {
  const [box, near, written] = [help, button, field].map((part) => part.getBoundingClientRect());
  if (box === undefined || near === undefined || written === undefined) {
    return "nowhere";
  }
  if (box.top >= written.bottom - 0.5) {
    return "under the field";
  }
  const level = box.top < near.bottom && box.bottom > near.top;
  return box.right <= near.left + 0.5 && level ? "at the left of the button" : "elsewhere";
};

test("Hint from right to left", async () => {
  await page.viewport(1200, 600);
  document.documentElement.dir = "rtl";
  onTestFinished(() => document.documentElement.removeAttribute("dir"));
  const openedIn = async (width: string) => {
    const host = await inPage(namedOutside("Three short words"), { width });
    const { button, field, help } = partsIn(host);
    await userEvent.click(button);
    await settled(help);
    return {
      buttonAfterTheField:
        button.getBoundingClientRect().right <= field.getBoundingClientRect().left + 0.5,
      place: placeFromRightToLeft(help, button, field),
      overTheField: overlaps(help, field),
    };
  };

  const wide = await openedIn("60rem");
  const narrower = await openedIn("32rem");

  const clear = { buttonAfterTheField: true, overTheField: false };
  expect({ wide, narrower }).toEqual({
    wide: { ...clear, place: "at the left of the button" },
    narrower: { ...clear, place: "under the field" },
  });
});

test("Help begins where its field does", async () => {
  await page.viewport(800, 600);
  onTestFinished(() => document.documentElement.removeAttribute("dir"));
  /** Where an open help is from the side at which its field begins. */
  const openedWith = async (side: "left" | "right", box: Readonly<Record<string, string>> = {}) => {
    // The name is longer than the help, so that its button is far from where the field begins.
    const rest = { label: "How many copies to borrow from this branch", size: "short" };
    const { button, field, help } = await helped(
      { ...rest, hint: "Three letters then four figures" },
      box,
    );
    await userEvent.click(button);
    await settled(help);
    const [seen, written] = [help.getBoundingClientRect(), field.getBoundingClientRect()];
    const off = seen[side] - written[side];
    return {
      fieldWidth: Math.round(written.width),
      overTheField: seen.bottom <= written.top + 0.5,
      fromItsStart: Math.abs(off) <= 1 ? "1 px at most" : `${Math.round(off)} px`,
    };
  };

  const leftToRight = await openedWith("left");
  document.documentElement.dir = "rtl";
  const rightToLeft = await openedWith("right");
  document.documentElement.removeAttribute("dir");
  const atTheFoot = { position: "absolute", bottom: "0px", left: "0px", width: "800px" };
  const withNoRoomUnder = await openedWith("left", atTheFoot);

  const begun = { fieldWidth: 160, fromItsStart: "1 px at most" };
  expect({ leftToRight, rightToLeft, withNoRoomUnder }).toEqual({
    leftToRight: { ...begun, overTheField: false },
    rightToLeft: { ...begun, overTheField: false },
    withNoRoomUnder: { ...begun, overTheField: true },
  });
});
