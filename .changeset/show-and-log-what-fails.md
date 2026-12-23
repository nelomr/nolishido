---
default: minor
---

# Show and log what fails in the window

`@nolishido/ui` has `LoadNotice`: it says that a load runs or has failed, with a button to try again. The text of
a running load shows after half a second. Its types are `LoadState` and `LoadTexts`.

`nolishido-shell` has the command `report_ui_error`, for the errors of a window that no code handles. It takes the
kind of the error, its source and its place, with no field for its message, and writes up to 100 in each run of
the app. An app that wants it declares it in `build.rs` and grants `allow-report-ui-error`. As with `app_info`, an
app that lists no commands in `build.rs` lets every window of its own pages call it.

Nolishido Core shows when its About screen is loading, and offers to try again when it fails. It writes to its log,
once in a run, each different error that no code handles, and each one of its own code that makes a load fail: its
kind, from a closed list, its source and its place.
