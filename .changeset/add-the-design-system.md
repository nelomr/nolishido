---
default: major
---

# Add the design system

`@nolishido/ui` is now a design system: design tokens and base styles (light theme only), the Atkinson
Hyperlegible Next and Mono fonts, the components `AppIcon`, `AppButton`, `TextInput`, `FieldRow` and
`ScreenHeader`, and `AppFrame`, the frame of a window with its sidebar. The stylesheet is
`@nolishido/ui/styles.css`.

Breaking: the export `PACKAGE_NAME` is gone, and the package now ships its sources, so an app that uses it
needs Vite with `@vitejs/plugin-vue` and Vue 3.5 or later.

The licence that `@nolishido/ui` declares changes from `MPL-2.0` to `MPL-2.0 AND OFL-1.1 AND ISC AND MIT`,
since it now carries the fonts and the icons of others.

The Nolishido Core app is drawn with it, with an About screen inside the frame. It now opens a light window
whatever the theme of the system, and needs macOS 13.3 or later.
