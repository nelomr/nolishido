// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Colours and times written as values in one CSS declaration, rather than read from a custom property.
// Allowed as colours: `CanvasText`, `Highlight`, `HighlightText`, `transparent`, `currentColor`, and
// `black` in a mask, where it means opaque, and `GrayText` inside forced colours, where it is the
// colour of the system for what is off.
import type { StyleDeclaration } from "./package-styles.ts";

const NAMED_COLOURS = `aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond
  blue blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson
  cyan darkblue darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen
  darkorange darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey
  darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite
  forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink
  indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral
  lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen
  lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta
  maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue
  mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin
  navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen
  paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple red
  rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue
  slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white
  whitesmoke yellow yellowgreen`;

const OTHER_SYSTEM_COLOURS = `accentcolor accentcolortext activetext buttonborder buttonface buttontext
  canvas field fieldtext graytext linktext mark marktext selecteditem selecteditemtext visitedtext`;

const COLOUR_WORDS = new Set(`${NAMED_COLOURS} ${OTHER_SYSTEM_COLOURS}`.split(/\s+/));

const COLOUR_FUNCTIONS = new Set(
  "color device-cmyk hsl hsla hwb lab lch oklab oklch rgb rgba".split(" "),
);

const MASKS = new Set(["mask-image", "-webkit-mask-image"]);

const FORCED_COLOURS = "@media (forced-colors: active)";

const HEX_COLOUR = /^#(?:[\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})$/i;

/** The value without what is text or an address, where a `#` or a colour name is neither. */
const bare = (value: string): string =>
  value.replaceAll(/"[^"]*"|'[^']*'/g, " ").replaceAll(/url\([^)]*\)/gi, " ");

const words = (value: string): string[] =>
  bare(value)
    .split(/[\s(),/*!]+/)
    .filter((word) => word !== "");

/** Whether a colour word is one that may be written where this declaration is. */
const allowedHere = (name: string, { property, conditions }: StyleDeclaration): boolean =>
  (name === "black" && MASKS.has(property)) ||
  (name === "graytext" && conditions.includes(FORCED_COLOURS));

export const writtenColours = (declaration: StyleDeclaration): string[] => {
  const { value } = declaration;
  const inWords = words(value).filter((word) => {
    const name = word.toLowerCase();
    return HEX_COLOUR.test(word) || (COLOUR_WORDS.has(name) && !allowedHere(name, declaration));
  });
  const inFunctions = [...bare(value).matchAll(/([a-z-]+)\(/gi)]
    .map((match) => match[1] ?? "")
    .filter((name) => COLOUR_FUNCTIONS.has(name.toLowerCase()))
    .map((name) => `${name}()`);
  return [...inWords, ...inFunctions];
};

const isTime = (word: string): boolean => {
  const lower = word.toLowerCase();
  if (!lower.endsWith("s")) {
    return false;
  }
  const amount = lower.slice(0, lower.endsWith("ms") ? -2 : -1);
  return amount !== "" && Number.isFinite(Number(amount));
};

export const writtenTimes = ({ value }: StyleDeclaration): string[] => words(value).filter(isTime);
