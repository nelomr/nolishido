# Storage

Read when: persisting anything, writing migrations, backups or exports, or adding monitor data.
Decided 2026-12-13 after comparing SQLCipher, sqlite3mc, sqlx, Turso/libSQL, DuckDB, redb/fjall, sled and
SurrealDB; revised the same day after the architecture audit.

## Engine

- SQLite encrypted with SQLCipher through `rusqlite` (`bundled-sqlcipher`, `backup`, `hooks`), pinned
  to an exact version. macOS uses CommonCrypto; Windows and Linux use
  `bundled-sqlcipher-vendored-openssl` (target-specific dependency).
- Migrations: a small runner of our own in `crates/core/store` over `PRAGMA user_version` (one `user_version`
  per database file). Each module embeds its migrations in its code as an ordered list of SQL texts; a
  migration's position is its index + 1. The runner applies every pending position in order, each in its
  own transaction that also sets `user_version` to that position, so a step and its version commit together.
  There are no down migrations. A file whose `user_version` is above the number of migrations the module
  knows is refused with `NewerSchema` and nothing changes. A failing step rolls back and the error
  (`Migration`) names its position. Migration SQL holds no `BEGIN`, `COMMIT` or `VACUUM` (the runner owns
  the transaction).
- WAL: every file is opened with `journal_mode=WAL` and `synchronous=FULL`, on every open, because
  `synchronous` is not stored in the file. In WAL, `FULL` keeps committed transactions across a power loss;
  `NORMAL` may roll back the latest ones.
- Not used: `sqlx` (no official cipher, conflicts with rusqlite), `tauri-plugin-sql` (no encryption,
  SQL exposed to the WebView), Turso/libSQL (encryption experimental, pre-1.0; revisit at 1.0),
  key-value stores (no encryption, no SQL).
- Fallback if the SQLCipher packaging stalls: SQLite3 Multiple Ciphers behind the same port.

## SQLCipher 4 → 5 (planned migration)

Checked 2026-12-20 against the official sources (SQLCipher GitHub releases, the 5.0.0-rc.1 CHANGELOG and
README, the Zetetic release post, crates.io):

- SQLCipher 4.22.0 was published on 2026-12-15 (SQLite 3.55.0 baseline). Upstream "strongly" recommends it,
  mainly for apps that open untrusted databases or run user-supplied SQL, and had expected 4.21.0 to be the
  last 4 release.
- SQLCipher 5.0.0-rc.1 was published the same day as a pre-release (beta testing only, not for
  production). It includes 4.22.0's changes and makes AES-256-GCM AEAD the default (per-page subkeys),
  raises the default page size to 8192 bytes and is not compatible with 4 by default: a 4 file opens only
  with `PRAGMA cipher_compatibility` or is converted with `PRAGMA cipher_migrate`.
- The documented scope of `PRAGMA cipher_migrate` is an in-place upgrade of a file made with default
  settings (4.x docs: from 1.x-3.x to 4; the 5.0.0-rc.1 CHANGELOG: converts 4 files). A file with
  non-default settings needs a manual `sqlcipher_export`. It is costly (it tries several settings), so it
  runs only for a file whose recorded format is older, never on every open, and needs a connection that may
  create files.
- CommonCrypto has no GCM (Apple's public `CommonCryptor.h` lists ECB, CBC, CFB, CTR, OFB, RC4 and CFB8
  only), so SQLCipher 5 deprecates its CommonCrypto provider behind a special compile define.

The engine pinned here is 4.21.0 (`rusqlite` 0.44.0 / `libsqlite3-sys` 0.41.0 pin `sqlcipher-src =421.0.0`).
It stays until a `rusqlite`/`libsqlite3-sys` release carries 4.22.0 (bump merged upstream in rusqlite
PR 2033 on 2026-12-17, unreleased): the store opens only its own files, runs no user SQL and denies
`ATTACH`, so the cases upstream stresses do not apply; no git dependency, no `[patch]`. The move to 4.22.0
is made with that release; 4.22 reads 4.21 files, so the fixture is not regenerated. Nolishido ships on 4.x
and moves to 5 later, under control:

- The cipher format version of each file is stored next to its key in the vault (not inside the file).
- Moving from 4 to 5 is always a deliberate, reviewed change, never a dependency bump (exact pin).
- On open, a file whose recorded format is older is backed up, migrated with `PRAGMA cipher_migrate`,
  verified and recorded. Later, a test migrates a 4.x fixture.
  The committed 4 → 5 migration test (backup, migrate, verify, record) comes with the change that moves
  to 5, not before.
- With SQLCipher 5 the macOS CommonCrypto provider is deprecated: plan vendored OpenSSL on macOS too.
- Fixture: `crates/core/store/tests/fixtures/sqlcipher-4.db` and `sqlcipher-4.json` (public repository)
  hold a 4.21.0 file (table `entries(value TEXT NOT NULL)`, rows `alpha`, `beta`, `gamma`,
  `user_version = 1`) and the facts to open it: trust domain `app`, file id `settings` and a low-entropy
  test master key (32 bytes of `0x11`, a test value, never a real key). A standalone scratch generator
  made it (HKDF-SHA256 file key, `rusqlite` with `bundled-sqlcipher`, `journal_mode = DELETE`); it never
  used the store or vault code, so the fixture is independent evidence of the 4 format. Test "The 4.x
  fixture reads back its rows" opens it through the store.
- Spike result (task 10.3, Linux container, sandboxed, nothing built on the host): SQLCipher 5.0.0-rc.1
  with OpenSSL migrated a copy of the fixture with `PRAGMA cipher_migrate` and reopened it under the 5
  defaults with the same rows and `user_version`. Input for the move to 5: a raw 32-byte key
  (`x'<64 hex>'`) makes 5.x warn about the "legacy raw key format" and suggest the full keyspec form.

## One database per module

- Each persisting module owns one file with its own migrations, at
  `<app data dir>/<trust domain id>/<module>.db`. The caller passes the app data dir; the store creates
  the trust domain's subdirectory. Membership in a trust domain is the directory itself: no manifest.
- `FilesExist` (decides whether a missing master key is an error or a first-run creation): true when any
  `*.db` exists in the trust domain's own subdirectory (`-wal` and `-shm` are ignored). Files of another
  trust domain never count, so a vertical's first open is not blocked by the app's files.
- Windows reserved device names (`con`, `prn`, `aux`, `nul`, `com1`-`com9`, `lpt1`-`lpt9`, with or without
  an extension) are refused as module names and as trust domain ids on every OS, so a name valid on macOS
  never fails on Windows.
- Open order: files exist → file key → cipher format check (a recorded format other than 4 is refused
  before the file is touched) → create the subdirectory → open the file → `PRAGMA key` → verify the key
  (a wrong key is refused) → WAL with `synchronous=FULL` → record format 4 when none is recorded (a new
  file, or one whose record was lost) → migrations → install the `ATTACH` guard.
- Modules never open another module's file; they call its facade. A store connection refuses `ATTACH`
  (an authorizer installed as the last open stage denies it, `ATTACH .. KEY ''` included, which would
  write a plaintext file); `VACUUM INTO` is denied by the same authorizer (observed). Read-only exports
  get their own API later, replacing the former "may `ATTACH`".
- Modules use the store's `rusqlite` re-export (`nolishido_store::rusqlite`) and declare no `rusqlite`
  of their own, so there is one pinned version; a `rusqlite` bump is a store `0.y` bump.
- Known limit: the holder of `connection_mut()` can replace the authorizer. The guard covers accidental
  SQL (an `ATTACH` built from data), not a hostile module: modules are compiled-in code and packs
  carry no SQL.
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
  (d) `rusqlite` copies the key pragma into its own `CString`, which is not zeroized.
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
