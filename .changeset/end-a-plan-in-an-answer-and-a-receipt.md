---
default: minor
---

# End a plan in an answer and a receipt

`nolishido-engine` takes the reply to the request of a plan and gives a `Run`: an answer or a failure, and a receipt.

- `PlannedRequest::finish` uses the request up. It takes an `HttpReply`, or a `NoReply`, and the time.
- Only a reply of status 200 and type `application/json`, of up to 1,048,576 bytes, is read. Any other is a `Failure`
  with a code, and with the status or the seconds to wait when the reply gives them. No text of an error is given.
- `Answered::detail` gives what follows the lines in each `Mode`, and nothing is asked again.
- A `Receipt` holds the pack, the question type, the time and each request with its host, its path without the query,
  whether it gave an answer, and its cost. It is a note for its owner, not a proof.
