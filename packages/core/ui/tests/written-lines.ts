// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What each line of an element shows, without its spaces; its characters are one code unit each. */
export const linesWritten = (element: Element): string[] => {
  const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
  const lines: string[] = [];
  let last: number | undefined;
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    const text = node.textContent ?? "";
    for (let at = 0; at < text.length; at += 1) {
      const character = text.charAt(at);
      if (character.trim() === "") {
        continue;
      }
      const range = document.createRange();
      range.setStart(node, at);
      range.setEnd(node, at + 1);
      // Where the line wraps, an engine also gives an empty box, at the end of the line before.
      const box = [...range.getClientRects()].find((each) => each.width > 0);
      const top = box?.top ?? Number.NaN;
      const goesOn =
        last !== undefined && box !== undefined && Math.abs(top - last) < box.height / 2;
      lines.push((goesOn ? (lines.pop() ?? "") : "") + character);
      last = top;
    }
  }
  return lines;
};

/** Where each line of an element ends at the right of the page. */
export const rightSidesOf = (element: Element): number[] => {
  const range = document.createRange();
  range.selectNodeContents(element);
  const sides = new Map<number, number>();
  for (const { top, right, width } of range.getClientRects()) {
    // Where the line wraps, an engine also gives an empty box, at the end of the line before.
    if (width > 0) {
      const line = Math.round(top);
      sides.set(line, Math.max(right, sides.get(line) ?? -Infinity));
    }
  }
  return [...sides.values()];
};
