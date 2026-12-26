---
default: patch
---

# Name the app in its tray

The items of the tray menu are `Show <product name>` and `Quit <product name>`, and the tooltip of the tray at
rest is the product name alone. `tooltip` of `nolishido-shell` gives that name alone for `TrayState::Idle`; the
other states are as they were.
