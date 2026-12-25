// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { userEvent } from "vite-plus/test/browser";
import { h, nextTick, shallowRef, watch } from "vue";

import { AppButton, AppNotice, type NoticeTone, TextArea, TextInput } from "../src/index.ts";
import { inPage, one, usePage } from "./in-page.ts";

usePage();

interface Focusable {
  focus(): void;
}

interface Selectable {
  select(): void;
}

test("Focus to a field and back", async () => {
  const button = shallowRef<Focusable>();
  const field = shallowRef<Focusable>();
  const area = shallowRef<Focusable>();
  const typed = { field: "", area: "" };
  let presses = 0;
  await inPage(() => [
    h(AppButton, { ref: button, label: "Borrow", onClick: () => (presses += 1) }),
    h(TextInput, {
      ref: field,
      modelValue: typed.field,
      label: "Title",
      "onUpdate:modelValue": (value: string) => (typed.field = value),
    }),
    h(TextArea, {
      ref: area,
      modelValue: typed.area,
      label: "Summary",
      "onUpdate:modelValue": (value: string) => (typed.area = value),
    }),
  ]);
  const focused: boolean[] = [];
  const takeTo = (part: Focusable | undefined, element: Element): void => {
    part?.focus();
    focused.push(document.activeElement === element);
  };

  takeTo(field.value, one("input", HTMLInputElement));
  await userEvent.keyboard("Atlas");
  takeTo(area.value, one("textarea", HTMLTextAreaElement));
  await userEvent.keyboard("Maps");
  takeTo(button.value, one("button", HTMLButtonElement));
  await userEvent.keyboard(" ");

  expect({ focused, typed, presses }).toEqual({
    focused: [true, true, true],
    typed: { field: "Atlas", area: "Maps" },
    presses: 1,
  });
});

test("An app can take the focus to it", async () => {
  const notice = shallowRef<Focusable>();
  const tone = shallowRef<NoticeTone>("neutral");
  const text = "The catalogue has not answered yet.";
  await inPage(() => h(AppNotice, { ref: notice, tone: tone.value, text }));
  /** The live region that holds the focus, and whether what has it says the text. */
  const focused = () => {
    const held = document.activeElement;
    return {
      region: held?.closest('[role="alert"], [role="status"]')?.getAttribute("role") ?? "none",
      saysIt: held !== document.body && held?.textContent.includes(text) === true,
    };
  };

  notice.value?.focus();
  const taken = focused();
  tone.value = "error";
  await nextTick();

  await expect
    .poll(() => ({ taken, moved: focused() }))
    .toEqual({
      taken: { region: "status", saysIt: true },
      moved: { region: "alert", saysIt: true },
    });
});

test("Focus that the app takes elsewhere as the notice changes region", async () => {
  const notice = shallowRef<Focusable>();
  const title = shallowRef<HTMLElement>();
  const tone = shallowRef<NoticeTone>("neutral");
  await inPage(() => [
    h("h2", { ref: title, tabindex: -1 }, "Loans"),
    h(AppNotice, { ref: notice, tone: tone.value, text: "The catalogue has not answered yet." }),
  ]);
  notice.value?.focus();
  // After the page is drawn, as an app does with what it has just put there.
  watch(tone, () => title.value?.focus(), { flush: "post" });

  tone.value = "error";
  await nextTick();
  await nextTick();

  expect(document.activeElement).toBe(title.value);
});

test("Focus with the text selected", async () => {
  const field = shallowRef<Selectable>();
  const area = shallowRef<Selectable>();
  await inPage(() => [
    h(TextInput, { ref: field, modelValue: "Atlas", label: "Title" }),
    h(TextArea, { ref: area, modelValue: "Maps of the coast", label: "Summary" }),
  ]);
  const taken = (part: Selectable | undefined, element: HTMLInputElement | HTMLTextAreaElement) => {
    part?.select();
    return {
      focused: document.activeElement === element,
      selected: element.value.slice(element.selectionStart ?? 0, element.selectionEnd ?? 0),
    };
  };
  const input = one("input", HTMLInputElement);
  const textarea = one("textarea", HTMLTextAreaElement);
  // With the cursor somewhere in the text, as after some writing.
  input.setSelectionRange(2, 2);
  textarea.setSelectionRange(2, 2);

  expect([taken(field.value, input), taken(area.value, textarea)]).toEqual([
    { focused: true, selected: "Atlas" },
    { focused: true, selected: "Maps of the coast" },
  ]);
});
