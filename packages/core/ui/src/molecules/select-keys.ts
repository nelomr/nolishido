// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

export interface KeyedOption {
  readonly label: string;
  readonly disabled?: boolean | undefined;
}

export interface SelectState {
  readonly open: boolean;
  readonly active: number;
  readonly typed: string;
  readonly typedAt: number;
}

export interface SelectKey {
  readonly key: string;
  readonly altKey: boolean;
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  readonly repeat: boolean;
  readonly isComposing: boolean;
  readonly at: number;
}

export interface SelectList {
  readonly options: readonly KeyedOption[];
  /** -1: none. */
  readonly chosen: number;
}

export interface SelectStep {
  readonly state: SelectState;
  readonly choose: number | undefined;
  readonly taken: boolean;
}

export const CLOSED: SelectState = { open: false, active: -1, typed: "", typedAt: 0 };

/** How long after a character the next one still goes on the same text, in ms. */
const TYPING_PAUSE = 500;
const PAGE = 10;
/** With Alt, the system takes these: in Windows, to open the menu of a window or to close it. */
const SYSTEM_WITH_ALT: ReadonlySet<string> = new Set(["Enter", " ", "F4"]);

/** The list as it opens; with no options it stays closed. */
export const opened: (list: SelectList) => SelectState = ({ options, chosen }) =>
  options.length === 0 ? CLOSED : { ...CLOSED, open: true, active: Math.max(chosen, 0) };

const openedAt = (list: SelectList, index: number): SelectState => {
  const state = opened(list);
  return state.open ? { ...state, active: index } : state;
};

/** The keys that open a closed list, each with where it opens. */
const OPENERS: ReadonlyMap<string, (list: SelectList) => SelectState> = new Map([
  ["ArrowDown", opened],
  ["ArrowUp", opened],
  ["F4", opened],
  ["Enter", opened],
  [" ", opened],
  ["Home", (list: SelectList) => openedAt(list, 0)],
  ["End", (list: SelectList) => openedAt(list, list.options.length - 1)],
]);

/** Where each key that moves goes, before the stop at the ends. */
const MOVES: ReadonlyMap<string, (active: number, last: number) => number> = new Map([
  ["ArrowDown", (active: number) => active + 1],
  ["ArrowUp", (active: number) => active - 1],
  ["Home", () => 0],
  ["End", (_active: number, last: number) => last],
  ["PageUp", (active: number) => active - PAGE],
  ["PageDown", (active: number) => active + PAGE],
]);

const left = (state: SelectState): SelectStep => ({ state, choose: undefined, taken: false });

const taken = (state: SelectState, choose?: number): SelectStep => ({ state, choose, taken: true });

/** Keys of the system, of the browser or of a text that is being composed. */
const isForeign = ({ key, altKey, ctrlKey, metaKey, isComposing }: SelectKey): boolean =>
  ctrlKey || metaKey || isComposing || (altKey && SYSTEM_WITH_ALT.has(key));

const isChooser = ({ key }: SelectKey): boolean => key === "Enter" || key === " ";

const goesOn = (state: SelectState, { at }: SelectKey): boolean =>
  state.typed !== "" && at - state.typedAt < TYPING_PAUSE;

/** A character is a part of a text; a space is one only after other characters. */
const isText = (state: SelectState, key: SelectKey): boolean =>
  Array.from(key.key).length === 1 && !key.altKey && (key.key !== " " || goesOn(state, key));

/**
 * Compared in lower case and without the accents that Latin, Greek and Cyrillic letters share. The
 * marks of other scripts, such as their vowels, are a part of the letter.
 */
const folded = (text: string): string =>
  text
    .normalize("NFD")
    .replaceAll(/\p{Script=Inherited}/gu, "")
    .toLowerCase();

/** The first option that begins with the text, from `start` and round to it. */
const found = (
  options: readonly KeyedOption[],
  text: string,
  start: number,
): number | undefined => {
  const order = options.map((_option, index) => (start + index) % options.length);
  return order.find((index) => folded(options[index]?.label ?? "").startsWith(text));
};

/** What is looked for and from where: one letter, also repeated, moves past the current option. */
const search = (
  state: SelectState,
  typed: string,
  { chosen }: SelectList,
): { readonly text: string; readonly start: number } => {
  const letters = Array.from(folded(typed));
  const first = letters[0] ?? "";
  const repeated = letters.every((letter) => letter === first);
  const after = state.open ? state.active + 1 : chosen + 1;
  return repeated ? { text: first, start: after } : { text: folded(typed), start: state.active };
};

const typing = (state: SelectState, key: SelectKey, list: SelectList): SelectStep => {
  if (list.options.length === 0) {
    return taken(CLOSED);
  }
  const typed = goesOn(state, key) ? state.typed + key.key : key.key;
  const { text, start } = search(state, typed, list);
  const base = state.open ? state : opened(list);
  const active = found(list.options, text, start) ?? base.active;
  return taken({ ...base, active, typed, typedAt: key.at });
};

const isShut = ({ options }: SelectList, index: number): boolean =>
  options[index]?.disabled === true;

/** The option to tell the app of: one that can be chosen and is not the chosen one. */
const choiceAt = (list: SelectList, index: number): number | undefined =>
  list.options[index] === undefined || isShut(list, index) || index === list.chosen
    ? undefined
    : index;

const confirms = (key: SelectKey): boolean =>
  isChooser(key) || (key.key === "ArrowUp" && key.altKey);

const changesNothing = ({ key, altKey }: SelectKey): boolean =>
  key === "F4" || (key === "ArrowDown" && altKey);

const onOpenList = (state: SelectState, key: SelectKey, list: SelectList): SelectStep => {
  const still = { ...state, typed: "", typedAt: 0 };
  if (confirms(key)) {
    return isShut(list, state.active) ? taken(still) : taken(CLOSED, choiceAt(list, state.active));
  }
  // Not taken, so that the focus goes on.
  if (key.key === "Tab") {
    return { state: CLOSED, choose: choiceAt(list, state.active), taken: false };
  }
  if (key.key === "Escape") {
    return taken(CLOSED);
  }
  if (changesNothing(key)) {
    return taken(still);
  }
  const move = MOVES.get(key.key);
  if (move === undefined) {
    return left(state);
  }
  const last = list.options.length - 1;
  return taken({ ...still, active: Math.min(Math.max(move(state.active, last), 0), last) });
};

const onClosedList = (state: SelectState, key: SelectKey, list: SelectList): SelectStep => {
  const open = OPENERS.get(key.key);
  return open === undefined ? left(state) : taken(open(list));
};

export const pressed: (state: SelectState, key: SelectKey, list: SelectList) => SelectStep = (
  state,
  key,
  list,
) => {
  if (isForeign(key)) {
    return left(state);
  }
  // A key that is held down chooses nothing.
  if (isChooser(key) && key.repeat) {
    return taken(state);
  }
  if (isText(state, key)) {
    return typing(state, key, list);
  }
  return state.open ? onOpenList(state, key, list) : onClosedList(state, key, list);
};

/** A press of the pointer on an option; closed, it does nothing. */
export const picked: (state: SelectState, index: number, list: SelectList) => SelectStep = (
  state,
  index,
  list,
) =>
  !state.open || isShut(list, index)
    ? left(state)
    : { state: CLOSED, choose: choiceAt(list, index), taken: false };

/** The state after the options change; `before` and `now` are their ids. */
export const kept: (
  state: SelectState,
  before: readonly string[],
  now: readonly string[],
  chosen: number,
) => SelectState = (state, before, now, chosen) => {
  if (!state.open) {
    return state;
  }
  if (now.length === 0) {
    return CLOSED;
  }
  const id = before[state.active];
  const same = id === undefined ? -1 : now.indexOf(id);
  return { ...state, active: same >= 0 ? same : Math.max(chosen, 0) };
};
