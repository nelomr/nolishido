// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What every option of a choice has. */
export interface ChoiceOption {
  /** What the app is told when it is chosen; used once in its list. */
  readonly id: string;
  /** The name of the option. */
  readonly label: string;
  /** The language of the name, when it is data in another one. */
  readonly lang?: string | undefined;
  /** A line that says more about the option, or why it cannot be chosen. */
  readonly note?: string | undefined;
  /** The language of the note, when it is data in another one. */
  readonly noteLang?: string | undefined;
  /** Words of the app before a note of data, such as one that says it is an example; not drawn alone. */
  readonly noteLead?: string | undefined;
}

/** An option of a select. */
export interface SelectOption extends ChoiceOption {
  /** True when it is listed and cannot be chosen; say why in `note`. */
  readonly disabled?: boolean | undefined;
}

/** An option of a radio list. */
export interface RadioOption extends ChoiceOption {
  /** A state of the option in a few words, seen beside its name. */
  readonly badge?: string | undefined;
}

/** Options that go together. */
export interface RadioGroup {
  /** The name of the group; without it the options are not set apart for a screen reader. */
  readonly label?: string | undefined;
  /** The language of the name, when it is data in another one. */
  readonly lang?: string | undefined;
  /** The options, in the order they are shown. */
  readonly options: readonly RadioOption[];
}
