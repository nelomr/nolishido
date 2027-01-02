// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Rows of a list with a button at their end and a name for a field, as a browser lays them out.
import { expect, test } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, nextTick, shallowRef, type VNode } from "vue";

import { AppButton, FieldRow, TextInput } from "../src/index.ts";
import {
  appStyleFirst,
  boxesAfter,
  every,
  inPage,
  isInside,
  leftEdges,
  linesOf,
  one,
  scrollsSideways,
  usePage,
  wordsOf,
} from "./in-page.ts";

usePage();

/**
 * A button of the app at the end of a row, which it describes by the name of that row. It keeps no
 * room at its sides, so that a short word fits in the column of the buttons.
 */
const actionOf =
  (label: string) =>
  ({ labelId }: { labelId: string }) =>
    h(AppButton, { label, variant: "quiet", class: "of-a-row", "aria-describedby": labelId });

const SMALL_BUTTON = ".of-a-row { padding-inline: 0; font-size: var(--text-sm); }";

/** How wide the column of the buttons is when nobody says: 3.5rem. */
const ACTION_COLUMN = 56;

/** A row with a value of the app and, when it is given one, a button. */
const row = (label: string, value: () => VNode, button?: string): VNode =>
  h(
    FieldRow,
    { label },
    button === undefined ? { default: value } : { default: value, action: actionOf(button) },
  );

const words = (text: string) => () => h("bdi", text);

const boxOf = (selector: string, within: ParentNode): DOMRect =>
  one(selector, HTMLElement, within).getBoundingClientRect();

test("Buttons in one column", async () => {
  await page.viewport(1200, 600);
  appStyleFirst(SMALL_BUTTON);
  appStyleFirst(
    ".rows-of-an-app { --field-row-name-width: 8.5rem; --field-row-value-width: 36rem; }",
  );
  appStyleFirst(".wide-buttons { --field-row-action-width: 6rem; }");
  const values = [
    words("Maps"),
    words("a1".repeat(32)),
    () => h("bdi", ["Ground floor", h("br"), "Second room", h("br"), "Third shelf"]),
  ];
  const shownWith = async (name?: string) => {
    const labels = ["Change", "Add", "Change"];
    const host = await inPage(
      () =>
        h("dl", { class: name }, [
          ...values.map((value, index) => row(`Shelf ${index + 1}`, value, labels[index])),
          row("Loans", words("None")),
        ]),
      { width: "60rem" },
    );
    const rows = every(".field-row", host);
    const buttons = every("button", host);
    const column = {
      edges: leftEdges(buttons).length,
      columns: new Set(leftEdges(buttons)).size,
      fit: buttons.every((button) => button.getBoundingClientRect().width <= ACTION_COLUMN),
      atTheEndOfTheirValue: rows.slice(0, buttons.length).map((held) => {
        const [value, button] = [boxOf("dd", held), boxOf("button", held)];
        return button.left >= value.right - 0.5 && button.top < value.bottom;
      }),
      describedBy: buttons.map(
        (button) =>
          document.getElementById(button.getAttribute("aria-describedby") ?? "")?.textContent,
      ),
      lines: rows.slice(0, values.length).map((held) => linesOf(one("dd bdi", HTMLElement, held))),
      withNoButtonTakesItsRoom:
        boxOf("dd", rows.at(-1) ?? host).right >=
        (leftEdges(buttons)[0] ?? Number.NaN) + ACTION_COLUMN - 0.5,
    };
    const widthOf = (part: string) => Math.round(boxOf(part, host).width);
    const fromTheEnd = Math.round(
      (rows[0]?.getBoundingClientRect().right ?? Number.NaN) -
        (leftEdges(buttons)[0] ?? Number.NaN),
    );
    return { column, fromTheEnd, name: widthOf("dt"), value: widthOf("dd") };
  };

  const asItIs = await shownWith();
  const ofAnApp = await shownWith("rows-of-an-app");
  const withWiderButtons = await shownWith("wide-buttons");

  const inOneColumn = {
    edges: 3,
    columns: 1,
    fit: true,
    atTheEndOfTheirValue: [true, true, true],
    describedBy: ["Shelf 1", "Shelf 2", "Shelf 3"],
    lines: [1, 1, 3],
    withNoButtonTakesItsRoom: true,
  };
  // With no width of the app, the names are as wide as today.
  expect({
    asItIs: { column: asItIs.column, fromTheEnd: asItIs.fromTheEnd, name: asItIs.name },
    ofAnApp: { column: ofAnApp.column, name: ofAnApp.name, value: ofAnApp.value },
    withWiderButtons: withWiderButtons.fromTheEnd,
  }).toEqual({
    asItIs: { column: inOneColumn, fromTheEnd: ACTION_COLUMN, name: 208 },
    ofAnApp: { column: inOneColumn, name: 136, value: 576 },
    withWiderButtons: 96,
  });
});

test("Field in the place of a value", async () => {
  await page.viewport(1200, 600);
  appStyleFirst(SMALL_BUTTON);
  appStyleFirst(".stepped { --field-row-step: 2.5rem; }");
  /** How high a row with a value of one line is. */
  const heightOfARow = async (name?: string): Promise<number> => {
    const row = () => h(FieldRow, { label: "Loans", value: "None" });
    const host = await inPage(() => h("dl", { class: name }, row()), { width: "60rem" });
    return Math.round(boxOf(".field-row", host).height);
  };
  const heights = { asToday: await heightOfARow(), ofTheApp: await heightOfARow("stepped") };
  // Today's row is 28 px high. An engine that rounds its line down draws it 1 px lower.
  const asToday = Math.abs(heights.asToday - 28) <= 1 ? "as today" : `${heights.asToday} px`;
  const editing = shallowRef(false);
  const value = ({ labelId }: { labelId: string }) =>
    editing.value ? h(TextInput, { modelValue: "Maps", labelledBy: labelId }) : h("bdi", "Maps");
  const host = await inPage(
    () =>
      h("dl", { class: "stepped" }, [
        h(FieldRow, { label: "Shelf" }, { default: value, action: actionOf("Change") }),
        h(FieldRow, { label: "Copies", value: "Three" }, { action: actionOf("Change") }),
      ]),
    { width: "60rem" },
  );
  const after = every(".field-row", host)[1] ?? host;
  const next = [after, ...every("dt, dd, button", after)];
  const given = { buttons: every("button", host).length, fields: every("input", host).length };

  const moved = await boxesAfter(next, async () => {
    editing.value = true;
    await nextTick();
  });

  expect({
    given,
    fields: every("input", host).length,
    moved,
    heights: { ...heights, asToday },
  }).toEqual({
    given: { buttons: 2, fields: 0 },
    fields: 1,
    moved: [],
    heights: { asToday: "as today", ofTheApp: 40 },
  });
});

test("Button of a narrow row", async () => {
  await page.viewport(800, 600);
  appStyleFirst(SMALL_BUTTON);
  const host = await inPage(() => h("dl", row("Shelf", words("a1".repeat(60)), "Change")), {
    width: "300px",
  });

  const buttons = every("button", host);
  const [list, name, value] = [host.getBoundingClientRect(), boxOf("dt", host), boxOf("dd", host)];
  const button = buttons[0]?.getBoundingClientRect() ?? new DOMRect();

  expect({
    buttons: buttons.length,
    buttonOnTheLineOfTheName: button.top < name.bottom && button.bottom > name.top,
    valueUnderBoth: value.top >= Math.max(name.bottom, button.bottom) - 0.5,
    valueFromTheSideOfTheName: Math.round(value.left - name.left),
    valueWidth: Math.round(value.width),
    buttonFromTheEnd: Math.round(list.right - button.right),
    outOfTheColumn: every("*", host).filter(
      (element) => element.getBoundingClientRect().right > list.right + 0.5,
    ),
    sideways: scrollsSideways(),
  }).toEqual({
    buttons: 1,
    buttonOnTheLineOfTheName: true,
    valueUnderBoth: true,
    valueFromTheSideOfTheName: 0,
    valueWidth: 300,
    buttonFromTheEnd: 0,
    outOfTheColumn: [],
    sideways: false,
  });
});

test("Field in a narrow row under its name", async () => {
  await page.viewport(800, 600);
  appStyleFirst(SMALL_BUTTON);
  appStyleFirst(".stepped { --field-row-step: 2.5rem; }");
  const field = ({ labelId }: { labelId: string }) =>
    h(TextInput, { modelValue: "", labelledBy: labelId });
  const host = await inPage(
    () =>
      h("dl", { class: "stepped" }, [
        h(FieldRow, { label: "Room" }, { default: field, action: actionOf("Cancel") }),
        h(FieldRow, { label: "Due back by" }, { default: field }),
      ]),
    { width: "300px" },
  );

  const apart = every(".field-row", host).map((held) => {
    const between = boxOf("input", held).top - boxOf("dt", held).bottom;
    return Math.round(between) >= 4 ? "4 px or more" : `${between.toFixed(1)} px`;
  });

  expect(apart).toEqual(["4 px or more", "4 px or more"]);
});

/** Whether two boxes share some of the page, with half a pixel for the rounding of a browser. */
const meets = (one: DOMRect, other: DOMRect): boolean =>
  one.left < other.right - 0.5 &&
  one.right > other.left + 0.5 &&
  one.top < other.bottom - 0.5 &&
  one.bottom > other.top + 0.5;

/** Whether part of a button is not there to be pressed, or its words do not fit in it. */
const isCut = (button: Element): boolean => {
  const { left, right, top, bottom, width, height } = button.getBoundingClientRect();
  const sides = [
    [left + 2, top + height / 2],
    [right - 2, top + height / 2],
    [left + width / 2, top + 2],
    [left + width / 2, bottom - 2],
  ] as const;
  const hidden = sides.some(([x, y]) => !button.contains(document.elementFromPoint(x, y)));
  return hidden || button.scrollWidth > button.clientWidth;
};

test("Button wider than its column", async () => {
  await page.viewport(1200, 600);
  const action = () => h(AppButton, { label: "Change", variant: "quiet" });
  const slots = { default: words("a1".repeat(200)), action };
  const host = await inPage(() => h("dl", h(FieldRow, { label: "Shelf" }, slots)), {
    width: "60rem",
  });

  const buttons = every("button", host);
  const button = buttons[0] ?? host;
  const box = button.getBoundingClientRect();

  expect({
    buttons: buttons.length,
    widerThanTheColumn: box.width > ACTION_COLUMN,
    wholeInItsRow: isInside(box, boxOf(".field-row", host)),
    linesOfItsWord: linesOf(button.querySelector("bdi") ?? button),
    cut: isCut(button),
    overTheValue: meets(box, wordsOf(one("dd bdi", HTMLElement, host))),
  }).toEqual({
    buttons: 1,
    widerThanTheColumn: true,
    wholeInItsRow: true,
    linesOfItsWord: 1,
    cut: false,
    overTheValue: false,
  });
});

test("Press on the name", async () => {
  await page.viewport(800, 600);
  await inPage(() =>
    h(
      "dl",
      h(
        FieldRow,
        { label: "Shelf", labelFor: "shelf-field" },
        { default: () => h(TextInput, { modelValue: "", id: "shelf-field" }) },
      ),
    ),
  );
  const field = one("input", HTMLInputElement);

  await userEvent.click(one("dt bdi", HTMLElement));

  expect({
    focused: document.activeElement === field,
    named: [...(field.labels ?? [])].map((label) => label.textContent.trim()),
  }).toEqual({ focused: true, named: ["Shelf"] });
});

test("Words of the app after the name of a row", async () => {
  await page.viewport(800, 600);
  const named = { label: "Étagère", labelLang: "fr", labelAfter: "(optional)" };
  const field = () => h(TextInput, { modelValue: "", id: "shelf-with-words" });
  const host = await inPage(() => [
    h("dl", h(FieldRow, { ...named, labelFor: "shelf-with-words" }, { default: field })),
    h("dl", h(FieldRow, { ...named, value: "Not set" })),
  ]);
  const terms = every("dt", host);

  expect({
    names: terms.map((term) => term.innerText.trim()),
    french: every('[lang="fr"]', host).map((marked) => marked.textContent.trim()),
  }).toEqual({
    names: ["Étagère (optional)", "Étagère (optional)"],
    french: ["Étagère", "Étagère"],
  });
  await expect
    .element(one("input", HTMLInputElement, host))
    .toHaveAccessibleName(named.label + " (optional)");
});

test("Name at the height of its field", async () => {
  await page.viewport(1200, 600);
  const field = ({ labelId }: { labelId: string }) =>
    h(TextInput, { modelValue: "Maps", labelledBy: labelId });
  const host = await inPage(() => h("dl", h(FieldRow, { label: "Shelf" }, { default: field })), {
    width: "60rem",
  });
  /** How far the middle of the name is from that of the field. */
  const apart = (): string => {
    const middle = ({ top, height }: DOMRect): number => top + height / 2;
    const name = wordsOf(one("dt bdi", HTMLElement, host));
    const off = middle(name) - middle(boxOf("input", host));
    return Math.abs(off) <= 1 ? "1 px at most" : `${off.toFixed(1)} px`;
  };

  const asItIs = apart();
  appStyleFirst(":root { font-size: 200%; }");
  const larger = apart();

  expect({ asItIs, larger }).toEqual({ asItIs: "1 px at most", larger: "1 px at most" });
});

test("Name of a row with no field of its own", async () => {
  await page.viewport(1200, 600);
  const rowOfAField = (label: string) =>
    h(
      FieldRow,
      { label },
      {
        default: ({ labelId }: { labelId: string }) =>
          h(TextInput, { modelValue: "", labelledBy: labelId }),
      },
    );
  const rows = () => [
    h(FieldRow, { label: "Loans", value: "None" }),
    h(
      FieldRow,
      { label: "Place" },
      { default: () => h("dl", [rowOfAField("Room"), rowOfAField("Shelf")]) },
    ),
    h(
      FieldRow,
      { label: "Title" },
      { default: () => h(TextInput, { modelValue: "", label: "On the spine" }) },
    ),
  ];
  const host = await inPage(() => h("dl", rows()), { width: "60rem" });
  const held = every(":scope > dl > .field-row", host);
  const down = held.map(
    (row) =>
      wordsOf(one(":scope > dt bdi", HTMLElement, row)).top - row.getBoundingClientRect().top,
  );
  const [ofAText = Number.NaN] = down;

  expect({
    rows: held.length,
    fields: every("input", host).length,
    lower: down.map((from) =>
      Math.abs(from - ofAText) <= 1 ? "1 px at most" : `${(from - ofAText).toFixed(1)} px`,
    ),
  }).toEqual({ rows: 3, fields: 3, lower: ["1 px at most", "1 px at most", "1 px at most"] });
});
