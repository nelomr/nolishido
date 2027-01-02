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
  /** How wide the row of the field is, or its place when it is in no row. */
  readonly placeWidth: number;
  /** True from right to left, where what is beside the button is at its left. */
  readonly rtl: boolean;
}

/** From what it goes by to the box, from the button to a box beside it, and from the window. */
const GAP = 4;
const BESIDE_GAP = 8;
const WINDOW_EDGE = 16;

/** Under this width, in rem, the row of a field is narrow. */
const NARROW = 28;

const WRITTEN = ["top", "left", "column", "width", "most", "room", "shift"];

/**
 * What the box goes under or over: under its anchor, and over the outer one when there is one, such
 * as the row of a field, whose name and buttons it must not cover. In a row with a step, a box of
 * text reaches further than its anchor.
 */
const aroundOf = (anchor: Element, held: DOMRect, outer: DOMRect): DOMRect => {
  const field = anchor.querySelector("input")?.getBoundingClientRect() ?? held;
  const top = Math.min(held.top, field.top, outer.top);
  return new DOMRect(held.x, top, held.width, Math.max(held.bottom, field.bottom) - top);
};

/**
 * A box goes by the closest element marked as its anchor, which is also its column. With none, it
 * goes by its button, inside the window.
 */
const surroundingsOf = (button: HTMLElement): Surroundings => {
  const near = button.getBoundingClientRect();
  const rtl = getComputedStyle(button).direction === "rtl";
  const anchor = button.closest("[data-hint-anchor]");
  if (anchor === null) {
    const width = document.documentElement.clientWidth - 2 * WINDOW_EDGE;
    const column = new DOMRect(WINDOW_EDGE, 0, width, 0);
    return { near, around: near, column, placeWidth: width, rtl };
  }
  const held = anchor.getBoundingClientRect();
  const outer =
    anchor.parentElement?.closest("[data-hint-anchor]")?.getBoundingClientRect() ?? held;
  const around = aroundOf(anchor, held, outer);
  return { near, around, column: held, placeWidth: outer.width, rtl };
};

/**
 * Where what is seen of the page ends: at the top of the foot of the page, when what the box goes by
 * begins over it.
 */
const floorUnder = (around: DOMRect): number => {
  const height = document.documentElement.clientHeight;
  const foot = document.querySelector("[data-page-foot]")?.getBoundingClientRect().top;
  return foot !== undefined && foot > around.top ? Math.min(height, foot) : height;
};

const write = (box: HTMLElement, name: string, value: string): void => {
  box.style.setProperty(`--hint-${name}`, value);
};

/** What a box beside the button has between it and the end of the column. */
const freeBeside = (near: DOMRect, column: DOMRect, rtl: boolean): number =>
  (rtl ? near.left - column.left : column.right - near.right) - BESIDE_GAP;

/** Writes how wide the box may be, and tells where it goes and what it has of room there. */
const decided = (
  box: HTMLElement,
  { near, around, column, placeWidth, rtl }: Surroundings,
  kind: HintKind,
): ReturnType<typeof placeHint> => {
  const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize);
  const narrow = kind.fills && placeWidth < NARROW * rem;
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
  const free = beside ? freeBeside(near, column, rtl) : 0;
  const first = placeHint({ ...sides, wanted: box.offsetHeight, free, width: box.offsetWidth });
  if (!beside || first.side === "beside") {
    return first;
  }
  box.style.removeProperty("--hint-most");
  return placeHint({ ...sides, wanted: box.offsetHeight, free: 0, width: 0 });
};

/**
 * Where the corner of the box is in the window. Not beside its button, a help begins where its field
 * does, and what is no help goes by its name.
 */
const cornerOf = (
  box: HTMLElement,
  { near, around, column, rtl }: Surroundings,
  side: HintSide,
  { fills }: HintKind,
): { readonly x: number; readonly y: number } => {
  if (side === "beside") {
    const x = rtl ? near.left - BESIDE_GAP - box.offsetWidth : near.right + BESIDE_GAP;
    return { x, y: near.top + near.height / 2 };
  }
  const start = rtl ? column.right - box.offsetWidth : column.left;
  const atName = Math.max(column.left, Math.min(near.left, column.right - box.offsetWidth));
  const x = fills ? start : atName;
  const y = side === "under" ? around.bottom + GAP : around.top - GAP - box.offsetHeight;
  return { x, y };
};

/**
 * Where the box goes, and by what. What is no help and is higher than the room by its row goes by its
 * button, over the row if it must.
 */
const placed = (
  box: HTMLElement,
  surroundings: Surroundings,
  kind: HintKind,
): ReturnType<typeof placeHint> & { readonly surroundings: Surroundings } => {
  const byItsRow = decided(box, surroundings, kind);
  if (kind.fills || box.offsetHeight <= byItsRow.room) {
    return { ...byItsRow, surroundings };
  }
  const byItsButton = { ...surroundings, around: surroundings.near };
  return { ...decided(box, byItsButton, kind), surroundings: byItsButton };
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
  const { side, room, surroundings } = placed(box, surroundingsOf(button), kind);
  write(box, "room", `${room}px`);
  if (side === "beside") {
    // The middle of the first line is that of the button.
    write(box, "shift", "calc(-0.5lh - var(--space-2))");
  }
  if (side === "over") {
    // At the whole width of its column it would seem to be of what is over it.
    box.style.removeProperty("--hint-width");
  }
  const { x, y } = cornerOf(box, surroundings, side, kind);
  const origin = parent.getBoundingClientRect();
  write(box, "left", `${x - origin.left}px`);
  write(box, "top", `${y - origin.top}px`);
};
