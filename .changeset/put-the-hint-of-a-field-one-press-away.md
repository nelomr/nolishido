---
default: minor
---

# Put the hint of a field one press away

`TextInput` can keep its hint behind a button: give the button a name with the new prop `hintLabel`. The new
prop `labelAfter` adds words of the app to the label, such as `(optional)`, and the new slot `hint` draws a
hint with parts of its own. `ScreenHeader` takes `describedBy`, the ids of texts that describe its title.

Some parts look different, with nothing to change in an app:

- `RadioList` draws no box around an option, and puts the second line beside the title where there is room.
  The rows reach a little out at each side, so that the radios are in line with the text around the list.
- `SelectField` draws the chosen option with the weight of the others, and its list is as wide as its longest
  option, up to the room of the window, not 24rem.
- `AppNotice` is as wide as what it says, up to the width of its place, not 40rem. A class of the app with a
  `max-width` still sets one.
