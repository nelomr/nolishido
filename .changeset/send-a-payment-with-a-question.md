---
default: minor
---

# Send a question again with a payment when its host asks for one

`nolishido-plan-executor` can give back a request that its host answered with 402 and its terms, and send it once more
with a payment that somebody else signed. `PlanExecutor::run` does what it did.

- `PlanExecutor::run_payable` gives an `UnpaidRequest` with the terms, which `run_with_payment` sends once more and
  `UnpaidRequest::into_run` ends with no payment.
- `nolishido-https-client`: a request takes one `payment-signature` header, and a reply gives `payment-required` and
  `payment-response`.
- `nolishido-engine`: `PlannedRequest::finish_paid` ends a request that was sent again with a payment, its receipt says
  so with the new cost `Cost::PaymentSent`, and `PlannedRequest::is_from` says which pack it was planned from.

Nothing here pays, signs, reads the terms or checks that a payment fits them.
