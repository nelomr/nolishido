---
default: minor
---

# Write store files through to the drive, and let them shrink

`nolishido-store` opens each file with `PRAGMA fullfsync`, so on macOS a commit ends when the drive has written it.
Each commit takes longer there, about 20 ms: write many rows in one transaction.

A file that it creates can give back the disk space of what is deleted from it, with `PRAGMA incremental_vacuum`, when
its module asks for it; the file shrinks at the next checkpoint. A file made before opens as before.
