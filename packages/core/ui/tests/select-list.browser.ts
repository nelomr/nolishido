// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A closed or open select as a browser lays it out, and what the pointer does to it.
import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, type MaybeRefOrGetter, nextTick, shallowRef, toValue } from "vue";

import { SelectField, type SelectOption } from "../src/index.ts";
import {
  every,
  inPage,
  isInside,
  linesOf,
  nth,
  one,
  scrollsSideways,
  settledList,
  usePage,
  windowBox,
  wordsOf,
} from "./in-page.ts";
import { loadPackageFonts } from "./package-fonts.ts";

usePage();

const ROLES: readonly SelectOption[] = [
  { id: "reader", label: "Reader" },
  { id: "clerk", label: "Clerk" },
  { id: "visitor", label: "Visitor" },
];

/** Shelves to choose from, the last of them always the same one. */
const shelves = (count: number): SelectOption[] => [
  ...Array.from({ length: count - 1 }, (_option, index) => ({
    id: `${index + 1}`,
    label: `Shelf ${index + 1}`,
  })),
  { id: "returns", label: "Returns desk" },
];

/** A select of an app that keeps what it is told. */
const selectIn = async (
  options: MaybeRefOrGetter<readonly SelectOption[]>,
  box: Readonly<Record<string, string>> = {},
  attributes: Readonly<Record<string, string>> = {},
) => {
  const chosen = shallowRef(toValue(options)[0]?.id ?? "");
  const told: string[] = [];
  const host = await inPage(
    () =>
      h(SelectField, {
        ...attributes,
        modelValue: chosen.value,
        label: "Shelf",
        options: toValue(options),
        "onUpdate:modelValue": (id: string) => {
          told.push(id);
          chosen.value = id;
        },
      }),
    box,
  );
  return { told, control: one('[role="combobox"]', HTMLElement, host) };
};

const expandedOf = (control: HTMLElement): string | null => control.getAttribute("aria-expanded");

/** The option that assistive technology is told that the keys point at. */
const pointedOption = (control: HTMLElement): HTMLElement | null =>
  document.getElementById(control.getAttribute("aria-activedescendant") ?? "");

const pointedAt = (control: HTMLElement): string | undefined =>
  pointedOption(control)?.textContent.trim();

/** Whether the pointed option is seen in a box, such as that of its list. */
const pointedIsIn = (control: HTMLElement, box: DOMRect): boolean => {
  const option = pointedOption(control);
  return option !== null && isInside(option.getBoundingClientRect(), box);
};

/** Opens with the keys and points at the last option. */
const openAtTheLast = async (control: HTMLElement): Promise<void> => {
  control.focus();
  await userEvent.keyboard("{Enter}");
  await settledList();
  await userEvent.keyboard("{End}");
};

test("Reason in the list", async () => {
  const reason = "Ask at the desk";
  const options = ROLES.map((option) =>
    option.id === "clerk" ? { ...option, disabled: true, note: reason } : option,
  );
  const { told, control } = await selectIn(options, { width: "200px" });
  control.focus();
  await userEvent.keyboard("{ArrowDown}{ArrowDown}");
  await settledList();

  await userEvent.keyboard("{Enter}");
  const shut = nth('[role="option"]', 1);
  await userEvent.click(shut);

  expect({
    unavailable: shut.getAttribute("aria-disabled"),
    says: shut.textContent.includes(reason),
    open: expandedOf(control),
    shows: control.textContent.trim(),
    told,
  }).toEqual({ unavailable: "true", says: true, open: "true", shows: "Reader", told: [] });
});

test("Press outside", async () => {
  const outside = await inPage(() => h("p", "Opening hours"));
  const { told, control } = await selectIn(ROLES, { width: "200px" });
  control.focus();
  await userEvent.keyboard("{ArrowDown}{ArrowDown}");
  await settledList();
  const before = pointedAt(control);

  await userEvent.click(one("p", HTMLParagraphElement, outside));
  await expect.poll(() => every('[role="listbox"]').length).toBe(0);

  expect({ before, open: expandedOf(control), shows: control.textContent.trim(), told }).toEqual({
    before: "Clerk",
    open: "false",
    shows: "Reader",
    told: [],
  });
});

test("Little room under the control", async () => {
  await page.viewport(640, 480);
  const options = Array.from({ length: 20 }, (_option, index) => ({
    id: `${index + 1}`,
    label: `Shelf ${index + 1}`,
  }));
  const { control } = await selectIn(options, {
    position: "fixed",
    bottom: "0px",
    left: "0px",
    width: "200px",
  });

  control.focus();
  await userEvent.keyboard("{Enter}");
  await settledList();
  await userEvent.keyboard("{End}");
  const list = await settledList();

  const last = every('[role="option"]').at(-1);
  const listBox = list.getBoundingClientRect();
  expect({
    over: listBox.bottom <= control.getBoundingClientRect().top,
    inWindow: isInside(listBox, windowBox()),
    lastInView: last !== undefined && isInside(last.getBoundingClientRect(), listBox),
    pointsAt: pointedAt(control),
  }).toEqual({ over: true, inWindow: true, lastInView: true, pointsAt: "Shelf 20" });
});

test("Control at the right of the window", async () => {
  await page.viewport(640, 480);
  const options = ["north", "south", "east"].map((side) => ({
    id: side,
    label: `Atlases and maps of the ${side} wing, `.padEnd(60, "x"),
  }));
  const { control } = await selectIn(options, {
    position: "absolute",
    top: "0px",
    right: "0px",
    width: "160px",
  });

  control.focus();
  await userEvent.keyboard("{Enter}");
  const list = await settledList();

  const listBox = list.getBoundingClientRect();
  const controlBox = control.getBoundingClientRect();
  expect({
    wider: listBox.width > controlBox.width,
    endsApart: Math.abs(Math.round(listBox.right - controlBox.right)),
    inWindow: isInside(listBox, windowBox()),
  }).toEqual({ wider: true, endsApart: 0, inWindow: true });
});

test("Long texts", async () => {
  await page.viewport(320, 640);
  const short = await selectIn(ROLES);
  const oneLine = short.control.getBoundingClientRect().height;
  const long = await selectIn(["a", "b", "c"].map((id) => ({ id, label: id.repeat(1000) })));
  const closed = {
    height: long.control.getBoundingClientRect().height,
    sideways: scrollsSideways(),
  };

  long.control.focus();
  await userEvent.keyboard("{Enter}");
  const list = await settledList();

  const options = every('[role="option"]');
  expect({
    closed,
    open: {
      height: long.control.getBoundingClientRect().height,
      sideways: scrollsSideways(),
      broken: options.map((option) => linesOf(one("bdi", HTMLElement, option)) > 1),
      cut: options.map((option) => option.scrollWidth > option.clientWidth),
      listSideways: list.scrollWidth > list.clientWidth,
      inWindow:
        list.getBoundingClientRect().left >= 0 &&
        list.getBoundingClientRect().right <= windowBox().right,
    },
  }).toEqual({
    closed: { height: oneLine, sideways: false },
    open: {
      height: oneLine,
      sideways: false,
      broken: [true, true, true],
      cut: [false, false, false],
      listSideways: false,
      inWindow: true,
    },
  });
});

test("Options that change while it is open", async () => {
  await page.viewport(640, 700);
  const options = shallowRef(shelves(5));
  // Under the control there is room for five options, and over it for many more.
  const { control } = await selectIn(options, {
    position: "fixed",
    bottom: "200px",
    left: "0px",
    width: "200px",
  });
  await openAtTheLast(control);

  options.value = shelves(30);

  await expect
    .poll(() => {
      const list = one('[role="listbox"]', HTMLElement).getBoundingClientRect();
      return {
        over: list.bottom <= control.getBoundingClientRect().top,
        inWindow: isInside(list, windowBox()),
        pointsAt: pointedAt(control),
        inView: pointedIsIn(control, list),
      };
    })
    .toEqual({ over: true, inWindow: true, pointsAt: "Returns desk", inView: true });
});

test("Window that gets lower while it is open", async () => {
  await page.viewport(640, 700);
  const { control } = await selectIn(shelves(30), { width: "200px" });
  await openAtTheLast(control);

  await page.viewport(640, 360);

  await expect
    .poll(() => ({
      pointsAt: pointedAt(control),
      inView: pointedIsIn(control, one('[role="listbox"]', HTMLElement).getBoundingClientRect()),
      inWindow: pointedIsIn(control, windowBox()),
    }))
    .toEqual({ pointsAt: "Returns desk", inView: true, inWindow: true });
});

test("Attributes given to a select", async () => {
  const { control } = await selectIn(
    ROLES,
    {},
    {
      id: "library-role",
      class: "library-wide",
      "aria-describedby": "library-role-help",
      // The select says by itself whether it can be used.
      "aria-disabled": "true",
    },
  );

  expect({
    id: control.id,
    class: control.classList.contains("library-wide"),
    describedBy: control.getAttribute("aria-describedby"),
    unavailable: control.getAttribute("aria-disabled"),
  }).toEqual({
    id: "library-role",
    class: true,
    describedBy: "library-role-help",
    unavailable: null,
  });
});

test("Select opened by a script", async () => {
  const outside = await inPage(() => h("p", "Opening hours"));
  const { control } = await selectIn(ROLES, { width: "200px" });

  control.click();
  await settledList();
  const opened = { focused: document.activeElement === control, open: expandedOf(control) };
  await userEvent.click(one("p", HTMLParagraphElement, outside));
  await nextTick();

  expect({ opened, afterPressOutside: expandedOf(control) }).toEqual({
    opened: { focused: true, open: "true" },
    afterPressOutside: "false",
  });
});

test("Options of a long text in a wide window", async () => {
  await page.viewport(1440, 900);
  const options = ["north", "south", "east"].map((side) => ({
    id: side,
    label:
      `Atlases and maps of the ${side} wing, read at the long tables and never lent to readers of the town`.slice(
        0,
        90,
      ),
  }));
  const { control } = await selectIn(options, { width: "200px" });

  control.focus();
  await userEvent.keyboard("{Enter}");
  const list = await settledList();

  expect({
    lines: every('[role="option"] bdi').map(linesOf),
    inWindow: isInside(list.getBoundingClientRect(), windowBox()),
  }).toEqual({ lines: [1, 1, 1], inWindow: true });
});

/** Where the name of a select is with respect to its control. */
const placeOfName = (name: DOMRect, control: DOMRect): string => {
  if (name.bottom <= control.top + 0.5) {
    return "over";
  }
  return name.right <= control.left + 0.5 ? "before" : "elsewhere";
};

/**
 * A select named `Show`, with its longest option chosen, in a holder with the properties given:
 * where its name is, how far from the control, and whether the chosen option is whole.
 */
const namedSelectIn = async (
  holder: Readonly<Record<string, string>>,
  labelBeside: boolean = true,
) => {
  const options = [
    { id: "short", label: "Short response" },
    { id: "full", label: "With full response" },
  ];
  const host = await inPage(
    () => h(SelectField, { modelValue: "full", label: "Show", options, labelBeside }),
    holder,
  );
  const control = one('[role="combobox"]', HTMLElement, host);
  const named = control.getAttribute("aria-labelledby") ?? "";
  const name = one(`#${CSS.escape(named)}`, HTMLElement, host).getBoundingClientRect();
  const box = control.getBoundingClientRect();
  const chosen = one("bdi", HTMLElement, control);
  const room = (chosen.parentElement ?? control).getBoundingClientRect().width;
  const place = placeOfName(name, box);
  return {
    name: place,
    gap: Math.round((place === "over" ? box.top - name.bottom : box.left - name.right) * 2) / 2,
    whole: wordsOf(chosen).width <= room + 0.5,
  };
};

test("Least width that the app says", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);
  const asks = { "--select-beside-min": "13rem" };

  const wide = await namedSelectIn({ ...asks, width: "248px" });
  const narrow = await namedSelectIn({ ...asks, width: "208px" });

  expect({
    wide: { name: wide.name, whole: wide.whole },
    narrow: { name: narrow.name, whole: narrow.whole },
  }).toEqual({ wide: { name: "before", whole: true }, narrow: { name: "over", whole: true } });
});

test("Name over the control when nothing is said", async () => {
  await loadPackageFonts();
  await page.viewport(800, 600);

  const wide = await namedSelectIn({ width: "208px" });
  const byItself = await namedSelectIn({ width: "180px" });
  const always = await namedSelectIn({ width: "180px" }, false);

  expect({
    wide: wide.name,
    byItself: { name: byItself.name, gap: byItself.gap },
  }).toEqual({ wide: "before", byItself: { name: "over", gap: always.gap } });
});
