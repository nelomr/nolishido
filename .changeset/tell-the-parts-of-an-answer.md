---
default: minor
---

# Tell what each part of an answer is, and show the whole response

`nolishido-pack` gives the parts of each line that `render_answer` prints, so an app can keep what was received apart
from the words of the pack. No line changes.

- `AnswerLine::Text` has `pieces`, a list of the new `LinePiece`: `Words` of the pack, or a `Value` with its label,
  the path it was read from, its text and its `ValueForm` (`Number`, `Text` or `Missing`). Joined, they are the line.
- `is_row` says whether the line is one item of a list.
- `readable_response` gives the JSON of a response with one member in each line and nothing hidden in it, up to
  4,194,304 bytes. It reads back as the same values.

`AnswerLine` can be cloned, and `PreviewError` can be cloned and compared.
