// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { type HintSide, placeHint } from "./hint-place.ts";

/** What a box that a button opens can do. */
export interface HintKind {
  /** It can go beside its button, since nothing is there. */
  readonly beside: boolean;
  /** In a narrow column it takes the whole of it. */
  readonly fills: boolean;
}

/** Numbers in px of what the box is placed with. */
interface Surroundings {
  /** The button that opens the box. */
  readonly near: DOMRect;
  /** What the box goes under or over. */
  readonly around: DOMRect;
  /** What the box stays inside, from side to side. */
  readonly column: DOMRect;
}

/** From what it goes by to the box, from the button to a box beside it, and from the window. */
const GAP = 4;
const BESIDE_GAP = 8;
const WINDOW_EDGE = 16;

/** Under this width, in rem, a column is narrow. */
const NARROW = 28;

const WRITTEN = ["top", "left", "column", "width", "most", "room", "shift"];

/**
 * What the box goes under or over: under its anchor, and over the outer one when there is one, such
 * as the row of a field, whose name and buttons it must not cover. In a row with a step, a box of
 * text reaches further than its anchor.
 */
const aroundOf = (anchor: Element, held: DOMRect): DOMRect => {
  const field = anchor.querySelector("input")?.getBoundingClientRect() ?? held;
  const outer =
    anchor.parentElement?.closest("[data-hint-anchor]")?.getBoundingClientRect() ?? held;
  const top = Math.min(held.top, field.top, outer.top);
  return new DOMRect(held.x, top, held.width, Math.max(held.bottom, field.bottom) - top);
};

/**
 * A box goes by the closest element marked as its anchor, which is also its column. With none, it
 * goes by its button, inside the window.
 */
const surroundingsOf = (button: HTMLElement): Surroundings => {
  const near = button.getBoundingClientRect();
  const anchor = button.closest("[data-hint-anchor]");
  if (anchor === null) {
    const width = document.documentElement.clientWidth - 2 * WINDOW_EDGE;
    return { near, around: near, column: new DOMRect(WINDOW_EDGE, 0, width, 0) };
  }
  const held = anchor.getBoundingClientRect();
  return { near, around: aroundOf(anchor, held), column: held };
};

/** Where what is seen of the page ends: at the top of the foot of the page, when it is further on. */
const floorUnder = (around: DOMRect): number => {
  const height = document.documentElement.clientHeight;
  const foot = document.querySelector("[data-page-foot]")?.getBoundingClientRect().top;
  return foot !== undefined && foot >= around.bottom ? Math.min(height, foot) : height;
};

const write = (box: HTMLElement, name: string, value: string): void => {
  box.style.setProperty(`--hint-${name}`, value);
};

/** Writes how wide the box may be, and tells where it goes and what it has of room there. */
const decided = (
  box: HTMLElement,
  { near, around, column }: Surroundings,
  kind: HintKind,
): ReturnType<typeof placeHint> => {
  const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  const narrow = kind.fills && column.width < NARROW * rem;
  const beside = kind.beside && !narrow;
  write(box, "column", `${column.width}px`);
  if (narrow) {
    write(box, "width", `${column.width}px`);
    write(box, "most", `${column.width}px`);
  }
  if (beside) {
    write(box, "most", "30rem");
  }
  const sides = { top: around.top, bottom: around.bottom, windowHeight: floorUnder(around) };
  const free = beside ? column.right - near.right - BESIDE_GAP : 0;
  const first = placeHint({ ...sides, wanted: box.offsetHeight, free, width: box.offsetWidth });
  if (!beside || first.side === "beside") {
    return first;
  }
  box.style.removeProperty("--hint-most");
  return placeHint({ ...sides, wanted: box.offsetHeight, free: 0, width: 0 });
};

/** Where the corner of the box is in the window. */
const cornerOf = (
  box: HTMLElement,
  { near, around, column }: Surroundings,
  side: HintSide,
): { readonly x: number; readonly y: number } => {
  if (side === "beside") {
    return { x: near.right + BESIDE_GAP, y: near.top + near.height / 2 };
  }
  const x = Math.max(column.left, Math.min(near.left, column.right - box.offsetWidth));
  const y = side === "under" ? around.bottom + GAP : around.top - GAP - box.offsetHeight;
  return { x, y };
};

/** Writes on an open box its place and its size, as custom properties. */
export const fitHint = (box: HTMLElement, button: HTMLElement, kind: HintKind): void => {
  for (const name of WRITTEN) {
    box.style.removeProperty(`--hint-${name}`);
  }
  const parent = box.offsetParent;
  if (parent === null) {
    return;
  }
  const surroundings = surroundingsOf(button);
  const { side, room } = decided(box, surroundings, kind);
  write(box, "room", `${room}px`);
  if (side === "beside") {
    // The middle of the first line is that of the button.
    write(box, "shift", "calc(-0.5lh - var(--space-2))");
  }
  if (side === "over") {
    // At the whole width of its column it would seem to be of what is over it.
    box.style.removeProperty("--hint-width");
  }
  const { x, y } = cornerOf(box, surroundings, side);
  const origin = parent.getBoundingClientRect();
  write(box, "left", `${x - origin.left}px`);
  write(box, "top", `${y - origin.top}px`);
};
