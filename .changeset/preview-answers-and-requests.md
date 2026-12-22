---
default: minor
---

# Preview answers and requests in the pack SDK

`@nolishido/pack-sdk` gains `previewAnswer` and `previewRequest`: from a catalog, inputs and a recorded
response body, they give the answer and the request of a question type with the app's own Rust code
compiled to wasm. A preview needs no network. A refusal is a `PreviewError` with a stable `code` and,
when there is one, the place of the fault in the catalog (`at`) or the name of the input (`input`). The format of
`catalog_schema` 1 does not change, and a new one gets a new number.
