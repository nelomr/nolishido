// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import FieldGridPart from "./molecules/field-grid.vue";

export { default as AppButton } from "./atoms/app-button.vue";
export { default as AppIcon } from "./atoms/app-icon.vue";
export type { ButtonVariant } from "./atoms/button-variant.ts";
export type { IconName } from "./atoms/icon-shapes.ts";
export { default as NamedValue } from "./atoms/named-value.vue";
export { default as StatusBadge } from "./atoms/status-badge.vue";
export { default as TextArea } from "./atoms/text-area.vue";
export { default as TextInput } from "./atoms/text-input.vue";
export { default as FieldsBlock } from "./blocks/fields-block.vue";
export type { ShownField } from "./blocks/shown-field.ts";
export type { ShownValue, ValueForm } from "./atoms/shown-value.ts";
export { default as TableBlock } from "./blocks/table-block.vue";
export type {
  TableColumn,
  TableRange,
  TableRow,
  TableTexts,
  TableTotal,
} from "./blocks/table-columns.ts";
export type { TableOrder } from "./blocks/table-order.ts";
export { default as TextBlock } from "./blocks/text-block.vue";
export type { TextLine, TextPiece } from "./blocks/text-line.ts";
export { default as AppFrame } from "./frame/app-frame.vue";
export type { FrameTexts, SidebarGroup, SidebarItem } from "./frame/sidebar-groups.ts";
export { default as AppNotice } from "./molecules/app-notice.vue";
export type { RadioGroup, RadioOption, SelectOption } from "./molecules/choice-option.ts";
export { default as FieldRow } from "./molecules/field-row.vue";
export { default as LoadNotice } from "./molecules/load-notice.vue";
export type { LoadState, LoadTexts } from "./molecules/load-state.ts";
export type { NoticeTone } from "./molecules/notice-tone.ts";
export { default as PageFoot } from "./molecules/page-foot.vue";
export { default as RadioList } from "./molecules/radio-list.vue";
export { default as ScreenHeader } from "./molecules/screen-header.vue";
export { default as SelectField } from "./molecules/select-field.vue";

/** @deprecated It is to go. Use `FieldRow`, which gives each value a line of its own. */
export const FieldGrid: typeof FieldGridPart = FieldGridPart;
