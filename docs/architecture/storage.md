# Storage

Read when: persisting anything, writing migrations, backups or exports, or adding monitor data.
Decided 2026-12-13 after comparing SQLCipher, sqlite3mc, sqlx, Turso/libSQL, DuckDB, redb/fjall, sled and
SurrealDB; revised the same day after the architecture audit.

## Engine

- SQLite encrypted with SQLCipher through `rusqlite` (`bundled-sqlcipher`, `backup`, `hooks`), pinned
  to an exact version. macOS uses CommonCrypto; Windows and Linux use
  `bundled-sqlcipher-vendored-openssl` (target-specific dependency).
- Migrations: a small runner of our own in `crates/core/store` over `PRAGMA user_version` (one `user_version`
  per database file). `rusqlite_migration` 2.9 requires `rusqlite ^0.43` and cannot follow rusqlite releases.
- Not used: `sqlx` (no official cipher, conflicts with rusqlite), `tauri-plugin-sql` (no encryption,
  SQL exposed to the WebView), Turso/libSQL (encryption experimental, pre-1.0; revisit at 1.0),
  key-value stores (no encryption, no SQL).
- Fallback if the SQLCipher packaging stalls: SQLite3 Multiple Ciphers behind the same port.

## SQLCipher 4 → 5 (planned migration)

SQLCipher 4.21 is the last 4.x release; 5.0 (AES-256-GCM, 8 KB pages, incompatible format) has no
release date. Nolishido ships on 4.x and migrates later, under control:

- The cipher format version of each file is stored next to its key in the vault (not inside the file).
- Moving from 4 to 5 is always a deliberate, reviewed change, never a dependency bump (exact pin).
- On open, a file whose recorded format is older is backed up, migrated with `PRAGMA cipher_migrate`,
  verified and recorded. Later, a test migrates a 4.x fixture.
- With SQLCipher 5 the macOS CommonCrypto provider is deprecated: plan vendored OpenSSL on macOS too.

## One database per module

- Each persisting module owns one file in the app data dir (`<module>.db`) with its own migrations.
  Modules never open another module's file; they call its facade. Read-only exports may `ATTACH`.
- No atomic commit across files (in WAL mode, transactions across attached databases are not atomic).
  Flows that touch several modules use **reserve → settle**: the budget reserves the amount
  durably in its own file before paying, then settles or releases it; the audit log receives each step
  with an idempotency key, so a crash never loses or duplicates a payment record.
- Sensitive verticals (e.g. health data) use their own file and their own master key; that data never
  leaves it.

## Keys

- One random 256-bit **master key** per trust domain (app; each sensitive vertical) in the OS keychain.
  Each file's key is derived with HKDF-SHA256(master key, trust domain and file id) and passed raw
  (`PRAGMA key = "x'…'"`); no passphrase KDF. One keychain item instead of one per file keeps macOS
  keychain prompts to a minimum when the app identity changes on update.
- File key derivation: HKDF-SHA256 (RFC 5869) with an empty salt, the trust domain's master key as input key
  material, info `nolishido-store-file-key/v1/<trust domain id>/<file id>` (`v1` is the derivation version)
  and a 32-byte output, via `aws-lc-rs`. Implemented in `crates/core/vault` (`src/adapters/hkdf_file_key.rs`,
  `src/domain/file_key_info.rs`). File keys are never stored or logged.
- Keychain service name: the bundle id for every item (`<bundle id>` for each app, and
  `com.nolishido.shell` for the neutral shell, so apps with distinct bundle ids never share entries).
- Keychain item (one per trust domain): account `master-key.<trust domain id>`, service the bundle id.
  Its value is the JSON document `{"v":1,"master_key":"<standard base64 of 32 bytes>","files":{"<file id>":<cipher format version>}}`.
  An unknown member, another `v`, another key length or a missing `files` is refused as a corrupt item.
- Missing-key rule: with no item and store files already existing, the vault returns the missing-master-key
  error and creates nothing (a lost item is never silently replaced); with no item and no files, it creates
  the master key. Recording a cipher format version for a trust domain with no item is refused with the
  same error and creates nothing; reading one returns none.
- Known limits: (a) the item writer first measures the document's exact length, then writes it into a zeroized
  buffer allocated once at that length that cannot grow, so it leaves no copy of a shorter text; a write that
  does not fill the buffer exactly, or a buffer that cannot be reserved, is refused, never reallocated; (b) a `master_key` value with JSON escapes is
  refused, but serde_json first copies it into its own non-zeroized scratch buffer (the vault's writer
  never emits escapes); a corrupt item whose string value lands on a mistyped member (an escaped
  `master_key` included) is copied by serde into the `serde_json::Error` message or serde_json's scratch
  buffer, never printed and not zeroized; (c) `Zeroizing<[u8; 32]>` values moved by value can leave stack
  copies (zeroize's documented caveat).
- Wiring rule: the item lock serialises one `Vault` instance, so the app builds one `Vault` per process.
- The vault stores only the master keys (one keychain item per trust domain, with an id) and records
  the cipher format version of each file; file keys are derived, never stored. Keys never appear in
  logs, errors or `Debug`.
- Windows Credential Manager entries use `Local` persistence (not roaming).

## Audit log

- Owned by `crates/core/audit` (when receipts exist). Receipts, payments and credential events
  live in `audit.db`: insert only. Triggers `RAISE(ABORT)` on UPDATE and DELETE; corrections are new
  rows. WAL with `synchronous=FULL`. Audit migrations only add; never backfill with UPDATE.
- Amounts are stored as exact decimal text with asset id and decimals, never as floats.
- Exportable to CSV/JSON for accounting.

## Monitor series

- Numeric samples in `monitors.db`, `WITHOUT ROWID` table keyed by `(monitor_id, ts)`.
- Retention: raw samples for a bounded window, then hourly/daily aggregates. Heavy analytics, if ever
  needed, export to Parquet or DuckDB (analytics only, never sensitive data).

## Backup and recovery

- Losing the keychain (reinstall, OS reset) must not mean losing history: the user can export an
  encrypted backup protected by a recovery passphrase they choose (Argon2id), or export a recovery key.
  Designed later; restore is tested.

## Later

- Analytics/GIS (later): DuckDB as a secondary store with statically built extensions; no runtime
  extension downloads without explicit approval; no sensitive data.
- Team sync (later): shared policies as end-to-end encrypted CRDT documents (Loro), never database
  replication.
