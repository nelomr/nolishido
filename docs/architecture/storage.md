# Storage

Read when: persisting anything or writing migrations.
Decided 2026-12-13 after comparing SQLCipher, sqlite3mc, sqlx, Turso/libSQL, DuckDB, redb/fjall, sled and
SurrealDB; revised the same day after the architecture audit.

## Engine

- SQLite encrypted with SQLCipher through `rusqlite` (`bundled-sqlcipher`, `hooks`), pinned
  to an exact version. macOS uses CommonCrypto; Windows and Linux use
  `bundled-sqlcipher-vendored-openssl` (target-specific dependency).
- Migrations: a small runner of our own in `crates/core/store` over `PRAGMA user_version` (one `user_version`
  per database file). Each module embeds its migrations in its code as an ordered list of SQL texts; a
  migration's position is its index + 1. The runner applies every pending position in order, each in its own
  transaction that also sets `user_version` to that position, so a step and its version commit together. That
  transaction takes the write lock first and reads `user_version` again under it, so two opens at once run
  each migration once. An open that has one to apply waits some 5 seconds for the lock, and then answers
  `Sqlite(DatabaseBusy)`; with none it takes no lock. On a new file it can answer that at once, since SQLite
  does not wait while the file changes to WAL. There are no down migrations. A file whose `user_version` is
  above the number of migrations the module knows is refused with `NewerSchema` and its data does not change.
  A failing step rolls back and the error (`Migration`) names its position. Migration SQL holds no `BEGIN` or
  `COMMIT` (the runner owns the transaction); what a store connection refuses is refused there too. Foreign
  keys stay checked in a migration, since `PRAGMA foreign_keys` does nothing in a transaction: to drop a table
  deletes its rows first, and `ON DELETE` acts on those that refer to it: `CASCADE` deletes them, `SET NULL`
  and `SET DEFAULT` change them.
- WAL: every file is opened with `journal_mode=WAL`, `synchronous=FULL` and `fullfsync=ON`, on every open,
  because the last two are not stored in the file. In WAL, `FULL` keeps committed transactions across a power
  loss; `NORMAL` may roll back the latest ones. On macOS that holds only with `fullfsync`, which makes a
  commit and a checkpoint wait for the drive: about 20 ms for each flush on the Mac where it was measured. A
  commit makes one; a checkpoint, and the first commit after it, two. The other systems ignore it.
- Disk space: a new file is made with `auto_vacuum=INCREMENTAL`, which SQLite takes only before its first
  page, or with a `VACUUM`. What is deleted leaves free pages, used by later rows; the module gives them back
  to the disk with `PRAGMA incremental_vacuum`, read to its last row. The file shrinks at the next complete
  checkpoint, at the latest when the last connection closes. The store gives nothing back by itself.
- Not used: `sqlx` (no official cipher, conflicts with rusqlite), `tauri-plugin-sql` (no encryption,
  SQL exposed to the WebView), Turso/libSQL (encryption experimental, pre-1.0),
  key-value stores (no encryption, no SQL).

## SQLCipher version

The engine pinned here is 4.21.0 (`rusqlite` 0.44.0 / `libsqlite3-sys` 0.41.0 pin `sqlcipher-src =421.0.0`),
with no git dependency and no `[patch]`. Upstream strongly recommends 4.22.0, mainly for apps that open
untrusted databases or run user-supplied SQL; 4.21.0 is acceptable here because the store opens only its own
files, runs no user SQL and denies `ATTACH`. Going from 4 to 5 is a deliberate, reviewed change, never a
dependency bump (exact pin). The pin is of `rusqlite`, which asks for `libsqlite3-sys` 0.41.x: a program with
a lock file of its own can get a later SQLCipher 4.

- The cipher format version of each file is stored next to its key in the vault (not inside the file).
- Fixture: `crates/core/store/tests/fixtures/sqlcipher-4.db` and `sqlcipher-4.json` (public repository)
  hold a 4.21.0 file (table `entries(value TEXT NOT NULL)`, rows `alpha`, `beta`, `gamma`,
  `user_version = 1`) and the facts to open it: trust domain `app`, file id `settings` and a low-entropy
  test master key (32 bytes of `0x11`, a test value, never a real key). A standalone scratch generator
  made it (HKDF-SHA256 file key, `rusqlite` with `bundled-sqlcipher`, `journal_mode = DELETE`); it never
  used the store or vault code, so the fixture is independent evidence of the 4 format. Test "The 4.x
  fixture reads back its rows" opens it through the store.

## One database per module

- Each persisting module owns one file with its own migrations, at
  `<app data dir>/<trust domain id>/<module>.db`. The caller passes the app data dir; the store creates
  the trust domain's subdirectory. Membership in a trust domain is the directory itself: no manifest.
- A copy of a file is made with every connection to it closed, and with its `-wal` if there is one. To put it
  back, close every connection and first delete the file that it replaces with its `-wal` and its `-shm`: an
  old `-wal` would be written over the copy, and can break it.
- `FilesExist` (decides whether a missing master key is an error or a first-run creation): true when any
  `*.db` exists in the trust domain's own subdirectory (`-wal` and `-shm` are ignored). Files of another
  trust domain never count, so a vertical's first open is not blocked by the app's files.
- Windows reserved device names (`con`, `prn`, `aux`, `nul`, `com1`-`com9`, `lpt1`-`lpt9`, with or without
  an extension) are refused as module names and as trust domain ids on every OS, so a name valid on macOS
  never fails on Windows.
- Open order: files exist → file key → cipher format check (a recorded format other than 4 is refused
  before the file is touched) → create the subdirectory → open the file → `PRAGMA key` → `fullfsync=ON`,
  before SQLite can write → verify the key (a wrong key is refused) → `auto_vacuum=INCREMENTAL`, only for a
  file with no pages → WAL with `synchronous=FULL` → record format 4 when none is recorded (a new file, or
  one whose record was lost) → install the guard → migrations.
- Modules never open another module's file; they call its facade. A store connection refuses `ATTACH`, and
  so does a migration (an authorizer installed before the migrations denies it, `ATTACH .. KEY ''` included,
  which would write a plaintext file); `VACUUM` and `VACUUM INTO` are denied by the same authorizer
  (observed).
- The same guard refuses, on the connection and in a migration, the pragmas that could write in clear or change
  the key, when they are given a value: `temp_store`, which can move temporary tables to a file in clear; every
  one whose name begins with `cipher_`, such as `cipher_profile` and `cipher_log`, which write files in clear, and
  `cipher_default_...`, which change the format of every file that the process opens later; and `key`, `rekey`,
  `hexkey`, `hexrekey`, `textkey`, `textrekey`, `cipher`, `rekey_cipher`, `kdf_iter`, `fast_kdf_iter` and
  `rekey_kdf_iter`. With no value they are allowed. Temporary tables stay in memory. A move to another SQLCipher
  reads its list of pragmas again: one with another beginning is not refused by itself.
- Modules use the store's `rusqlite` re-export (`nolishido_store::rusqlite`) and declare no `rusqlite`
  of their own, so there is one pinned version; a `rusqlite` bump is a store `0.y` bump.
- Known limit: the holder of `connection_mut()` can replace the authorizer. The guard covers accidental
  SQL (an `ATTACH` built from data), not a hostile module: modules are compiled-in code and packs
  carry no SQL.
- No atomic commit across files (in WAL mode, transactions across attached databases are not atomic).
- Sensitive verticals use their own file and their own master key; that data never
  leaves it.

## Keys

- One random 256-bit **master key** per trust domain (app; each sensitive vertical) in the OS keychain.
  Each file's key is derived with HKDF-SHA256(master key, trust domain and file id) and passed raw
  (`PRAGMA key = "x'…'"`); no passphrase KDF. When the app is not signed with a certificate of Apple, macOS
  asks the person for each keychain item after each update of the app. So one item for all the files of a trust
  domain asks once, and not once for each file.
- File key derivation: HKDF-SHA256 (RFC 5869) with an empty salt, the trust domain's master key as input key
  material, info `nolishido-store-file-key/v1/<trust domain id>/<file id>` (`v1` is the derivation version)
  and a 32-byte output, via `aws-lc-rs`. Implemented in `crates/core/vault` (`src/adapters/hkdf_file_key.rs`,
  `src/domain/file_key_info.rs`). File keys are never stored or logged. So the bundle id, a trust domain and a
  file id never change after a release: each leads to another key.
- Keychain service name: the bundle id for every item (`<bundle id>` for each app, and
  `com.nolishido.shell` for the neutral shell, so apps with distinct bundle ids never share entries).
- Keychain item (one per trust domain): account `master-key.<trust domain id>`, service the bundle id.
  Its value is the JSON document `{"v":1,"master_key":"<standard base64 of 32 bytes>","files":{"<file id>":<cipher format version>}}`.
  An unknown member, another `v`, another key length or a missing `files` is refused as a corrupt item.
- Keychain item of a signing key: account `signing-key.<name>`, service the bundle id. Its value is the JSON document
  `{"v":1,"algorithm":"ed25519","name":"<name>","seed":"<standard base64 of 32 bytes>","public_key":"<the same>"}`. An
  unknown or missing member, another `v` or algorithm, another name, or a public key that is not that of the seed is
  refused as a corrupt item. It is made only when asked, never by reading, and its public key is given after the item was
  read back. `Vault::export_signing_key` gives its seed, after the same checks as to sign, and writes nothing. A key made
  with a short seed has `"algorithm":"ed25519-from-sha512-half"` and 16 bytes in `seed`; the first half of their
  SHA-512 is the private key. `Vault::export_short_seed` gives the 16. There is no other way out. An earlier version
  refuses that item as corrupt.
- Missing-key rule: with no item and store files already existing, the vault returns the missing-master-key
  error and creates nothing (a lost item is never silently replaced); with no item and no files, it creates
  the master key. Recording a cipher format version for a trust domain with no item is refused with the
  same error and creates nothing; reading one returns none. If the keychain item is lost, the files of its
  trust domain cannot be read again, and there is no backup.
- Never-replace rule: a new master key or signing key is added (`KeychainStore::add`) and, but for the case of Windows below, never replaces an item, since
  a keychain may say that there is none when it could not look. If the item is there, the master key is read and used,
  and the signing key is refused. Only recording a cipher format version replaces an item, right after reading it.
  Windows has no call that only adds, so there the vault looks again before it writes,
  and two processes that make the same key at once can still replace one.
- Known limits: (a) the item writer first measures the document's exact length, then writes it into a zeroized
  buffer allocated once at that length that cannot grow, so it leaves no copy of a shorter text; a write that
  does not fill the buffer exactly, or a buffer that cannot be reserved, is refused, never reallocated; (b) a `master_key` value with JSON escapes is
  refused, but serde_json first copies it into its own non-zeroized scratch buffer (the vault's writer
  never emits escapes); a corrupt item whose string value lands on a mistyped member (an escaped
  `master_key` included) is copied by serde into the `serde_json::Error` message or serde_json's scratch
  buffer, never printed and not zeroized; (c) `Zeroizing<[u8; 32]>` values moved by value can leave stack
  copies (zeroize's documented caveat).
  (d) `rusqlite` copies the key pragma into its own `CString`, which is not zeroized.
- Wiring rule: the item lock serialises one `Vault` instance, so the app builds one `Vault` per process. Two processes at
  once are safe for the keys on macOS and not on Windows.
- The vault stores only the master keys (one keychain item per trust domain, with an id) and the signing keys (one item
  each), and records the cipher format version of each file; file keys are derived, never stored. Keys never appear in
  logs, errors or `Debug`.
- Windows Credential Manager entries use `Local` persistence (not roaming), and hold
  2,560 bytes: at least 60 files in each trust domain.
