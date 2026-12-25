---
default: patch
---

# Read the numbers of a response the same in every build

This is about `nolishido-pack` in an app where some crate turns on the feature `arbitrary_precision` of `serde_json`,
which Cargo then turns on for all of them. In any other app nothing changes.

There, a number that is not an integer of 64 bits, such as `0.5`, is now read as in any other build. Before:

- `render_answer` and `readable_response` read it as an object, not as a number.
- It counted as two values, so a response or a manifest with many decimals could be refused for its size.
- A number too large for a double, such as `1e400`, was not refused in a response, nor in a section of the manifest
  whose content is not checked yet, such as `theme`.
