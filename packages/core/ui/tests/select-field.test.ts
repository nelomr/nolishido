// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A closed select is drawn as an app draws it. A select that is open is drawn with its view, with
// what is open and pointed at as what holds its state gives them.
import { expect, test } from "vite-plus/test";
import { nextTick, shallowRef } from "vue";

import { SelectField, type SelectOption } from "../src/index.ts";
import SelectFieldView from "../src/molecules/select-field-view.vue";
import { useSelect } from "../src/molecules/use-select.ts";
import { inComponent } from "./component-scope.ts";
import {
  drawnTexts,
  elementsByRole,
  exposedTextOf,
  type MarkupElement,
  markedTexts,
  readMarkup,
  referenced,
  rendered,
  visibleNameOfField,
} from "./rendered-markup.ts";

const ROLES: readonly SelectOption[] = [
  { id: "reader", label: "Reader" },
  { id: "clerk", label: "Clerk" },
  { id: "visitor", label: "Visitor" },
];

const PLACES: readonly SelectOption[] = [
  { id: "hall", label: "Entrance hall" },
  { id: "garden", label: "Garden" },
  { id: "archive", label: "Archive" },
];

const closedSelect = async (props: Record<string, unknown>) =>
  readMarkup(await rendered(SelectField, props));

const openView = async (props: Record<string, unknown>) =>
  readMarkup(await rendered(SelectFieldView, { open: true, active: 0, byKeys: false, ...props }));

const controlsOf = (root: MarkupElement) =>
  elementsByRole(root, "combobox").map((control) => ({
    name: visibleNameOfField(root, control),
    shows: exposedTextOf(control),
    expanded: control.attributes.get("aria-expanded"),
  }));

/** Each list, and whether a control says that it is the one that it opens. */
const listsOf = (root: MarkupElement) =>
  elementsByRole(root, "listbox").map((list) => ({
    name: visibleNameOfField(root, list),
    ofTheControl: elementsByRole(root, "combobox").some(
      (control) => referenced(root, control.attributes.get("aria-controls"))[0] === list,
    ),
    options: elementsByRole(list, "option").map((option) => ({
      text: exposedTextOf(option),
      selected: option.attributes.get("aria-selected"),
    })),
  }));

const textsIn = (element: MarkupElement): string[] => drawnTexts(element).map(({ text }) => text);

/** The texts of the option that assistive technology is told that the keys point at. */
const pointedAt = (root: MarkupElement): string[] =>
  elementsByRole(root, "combobox")
    .flatMap((control) => referenced(root, control.attributes.get("aria-activedescendant")))
    .flatMap(textsIn);

const isKeyboardEvent = (event: Event): event is KeyboardEvent => "key" in event;

const keyDown = (key: string, altKey = false, repeat = false): KeyboardEvent => {
  const event = Object.assign(new Event("keydown", { cancelable: true }), {
    key,
    altKey,
    ctrlKey: false,
    metaKey: false,
    shiftKey: false,
    repeat,
    isComposing: false,
  });
  if (!isKeyboardEvent(event)) {
    throw new Error("Not a key");
  }
  return event;
};

/** A select in use: what the app gives it, what it tells the app, and a clock that the test sets. */
const selectInUse = (options: readonly SelectOption[], chosen: string) => {
  const given = shallowRef(options);
  const told: string[] = [];
  let time = 0;
  const { made: select } = inComponent(() =>
    useSelect({
      options: () => given.value,
      chosen: () => chosen,
      choose: (id) => {
        told.push(id);
      },
      now: () => time,
    }),
  );
  const draw = () =>
    openView({
      modelValue: chosen,
      label: "Role",
      options: given.value,
      open: select.open.value,
      active: select.active.value,
      byKeys: select.byKeys.value,
    });
  return {
    told,
    draw,
    press: (key: string, at = time, altKey = false, repeat = false): KeyboardEvent => {
      time = at;
      const event = keyDown(key, altKey, repeat);
      select.press(event);
      return event;
    },
    give: async (next: readonly SelectOption[]): Promise<void> => {
      given.value = next;
      await nextTick();
    },
    seen: async () => ({ open: select.open.value, pointsAt: pointedAt(await draw()) }),
  };
};

test("Closed and open", async () => {
  const props = { modelValue: "garden", label: "Place", options: PLACES };

  const closed = await closedSelect(props);
  const open = await openView({ ...props, active: 1 });

  const control = { name: "Place", shows: "Garden" };
  expect({
    closed: { controls: controlsOf(closed), lists: listsOf(closed) },
    open: { controls: controlsOf(open), lists: listsOf(open) },
  }).toEqual({
    closed: { controls: [{ ...control, expanded: "false" }], lists: [] },
    open: {
      controls: [{ ...control, expanded: "true" }],
      lists: [
        {
          name: "Place",
          ofTheControl: true,
          options: [
            { text: "Entrance hall", selected: "false" },
            { text: "Garden", selected: "true" },
            { text: "Archive", selected: "false" },
          ],
        },
      ],
    },
  });
});

test("Two options, two languages", async () => {
  const name = "Salle des cartes";
  const options = [
    { id: "maps", label: name, lang: "fr", note: "On the first floor" },
    { id: "reading", label: "Reading room" },
  ];
  const props = { modelValue: "maps", label: "Room", options };

  const closed = await closedSelect(props);
  const open = await openView(props);

  const marked = { lang: "fr", text: name };
  expect({ closed: markedTexts(closed), open: markedTexts(open) }).toEqual({
    closed: [marked],
    open: [marked, marked],
  });
});

test("Chosen one that is not in the list", async () => {
  const closed = await closedSelect({ modelValue: "porter", label: "Role", options: ROLES });
  const select = selectInUse(ROLES, "porter");

  select.press("ArrowDown");
  const open = await select.draw();

  expect({
    shows: controlsOf(closed).map(({ shows }) => shows),
    pointsAt: pointedAt(open),
    selected: listsOf(open).flatMap(({ options }) => options.map(({ selected }) => selected)),
  }).toEqual({
    shows: [""],
    pointsAt: ["Reader"],
    selected: ["false", "false", "false"],
  });
});

test("Nothing to choose from", async () => {
  const closed = await closedSelect({ modelValue: "", label: "Role", options: [] });
  const select = selectInUse([], "");

  const down = select.press("ArrowDown");
  const after = await select.seen();

  expect({
    drawn: elementsByRole(closed, "combobox").map(({ attributes }) => ({
      unavailable: attributes.get("aria-disabled"),
      focusable: attributes.get("tabindex"),
      expanded: attributes.get("aria-expanded"),
    })),
    openAfterTheKey: after.open,
    taken: down.defaultPrevented,
  }).toEqual({
    drawn: [{ unavailable: "true", focusable: "0", expanded: "false" }],
    openAfterTheKey: false,
    taken: true,
  });
});

test("Options that change while it is open", async () => {
  const [reader, clerk, visitor] = ROLES;
  const select = selectInUse(ROLES, "reader");
  select.press("ArrowDown");
  select.press("ArrowDown");

  await select.give([visitor, reader, clerk].flatMap((option) => option ?? []));
  const moved = await select.seen();
  await select.give([visitor, reader].flatMap((option) => option ?? []));
  const gone = await select.seen();

  expect({ moved, gone }).toEqual({
    moved: { open: true, pointsAt: ["Clerk"] },
    gone: { open: true, pointsAt: ["Reader"] },
  });
});

test("Choosing with the keys", async () => {
  const select = selectInUse(ROLES, "reader");

  select.press("ArrowDown");
  const opened = await select.seen();
  select.press("ArrowDown");
  const moved = await select.seen();
  select.press("Enter");
  const after = await select.seen();

  expect({ opened, moved, open: after.open, told: select.told }).toEqual({
    opened: { open: true, pointsAt: ["Reader"] },
    moved: { open: true, pointsAt: ["Clerk"] },
    open: false,
    told: ["clerk"],
  });
});

test("Keys that open it", async () => {
  const closedOnClerk = () => {
    const select = selectInUse(ROLES, "clerk");
    return async (key: string, altKey = false) => {
      const event = select.press(key, 0, altKey);
      const seen = await select.seen();
      return { ...seen, taken: event.defaultPrevented, told: [...select.told] };
    };
  };
  const third = closedOnClerk();

  const seen = {
    home: await closedOnClerk()("Home"),
    end: await closedOnClerk()("End"),
    f4: await third("F4"),
    f4Again: await third("F4"),
    withAlt: await closedOnClerk()("F4", true),
    spaceWithAlt: await closedOnClerk()(" ", true),
  };

  const openAt = (name: string) => ({ open: true, pointsAt: [name], taken: true, told: [] });
  const leftToTheSystem = { open: false, pointsAt: [], taken: false, told: [] };
  expect(seen).toEqual({
    home: openAt("Reader"),
    end: openAt("Visitor"),
    f4: openAt("Clerk"),
    f4Again: openAt("Clerk"),
    // With Alt the key goes on to the system.
    withAlt: leftToTheSystem,
    spaceWithAlt: leftToTheSystem,
  });
});

test("Enter held down", async () => {
  const select = selectInUse(ROLES, "reader");

  select.press("Enter", 0);
  const first = await select.seen();
  select.press("Enter", 500, false, true);
  const held = await select.seen();

  expect({ first: first.open, held: held.open, told: select.told }).toEqual({
    first: true,
    held: true,
    told: [],
  });
});

test("Leaving with nothing changed", async () => {
  const select = selectInUse(ROLES, "reader");
  select.press("ArrowDown");
  select.press("ArrowDown");

  const before = await select.seen();
  select.press("Escape");
  const after = await select.seen();

  expect({ before, open: after.open, told: select.told }).toEqual({
    before: { open: true, pointsAt: ["Clerk"] },
    open: false,
    told: [],
  });
});

test("Leaving with Tab", async () => {
  const tabbedFrom = async (options: readonly SelectOption[]) => {
    const select = selectInUse(options, "reader");
    select.press("ArrowDown");
    select.press("ArrowDown");
    const before = await select.seen();
    const tab = select.press("Tab");
    const after = await select.seen();
    return {
      before,
      open: after.open,
      focusHeld: tab.defaultPrevented,
      told: select.told,
    };
  };
  const shut = ROLES.map((option) => ({ ...option, disabled: option.id === "clerk" }));

  const seen = { can: await tabbedFrom(ROLES), cannot: await tabbedFrom(shut) };

  const left = { before: { open: true, pointsAt: ["Clerk"] }, open: false, focusHeld: false };
  expect(seen).toEqual({
    can: { ...left, told: ["clerk"] },
    cannot: { ...left, told: [] },
  });
});

test("One letter, again, and a word", async () => {
  const names = ["Atlas", "Library", "Lists", "Maps"];
  const options = names.map((name) => ({ id: name.toLowerCase(), label: name }));
  const select = selectInUse(options, "atlas");
  select.press("ArrowDown");
  const pointsAt = async () => (await select.seen()).pointsAt;

  select.press("l", 1000);
  const first = await pointsAt();
  select.press("l", 1100);
  const again = await pointsAt();
  select.press("l", 2100);
  select.press("i", 2300);
  select.press("b", 2500);
  const word = await pointsAt();

  expect([first, again, word]).toEqual([["Library"], ["Lists"], ["Library"]]);
});

test("Reason in the list", async () => {
  const reason = "Ask at the desk";
  const options = ROLES.map((option) =>
    option.id === "clerk" ? { ...option, disabled: true, note: reason } : option,
  );
  const select = selectInUse(options, "reader");
  select.press("ArrowDown");
  select.press("ArrowDown");

  const enter = select.press("Enter");
  const root = await select.draw();

  expect({
    options: elementsByRole(root, "option").map((option) => ({
      texts: textsIn(option),
      unavailable: option.attributes.get("aria-disabled") === "true",
    })),
    open: controlsOf(root).map(({ expanded }) => expanded),
    // A key that the select takes sends no form.
    taken: enter.defaultPrevented,
    told: select.told,
  }).toEqual({
    options: [
      { texts: ["Reader"], unavailable: false },
      { texts: ["Clerk", reason], unavailable: true },
      { texts: ["Visitor"], unavailable: false },
    ],
    open: ["true"],
    taken: true,
    told: [],
  });
});
