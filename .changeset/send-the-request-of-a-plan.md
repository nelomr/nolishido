---
default: minor
---

# Send the request of a plan to the host of its pack

`nolishido-plan-executor`, a new library that is not published, takes a plan and ends its run.

- `PlanExecutor::run` asks the host of the pack once, with the address that the plan showed, over the rules of
  `nolishido-https-client`, and reads the body only when it is used.
- A plan made from other signed bytes than those of the pack just loaded is not sent.
- A failure of the connection ends the run too, with a receipt that says whether the request may have left.
