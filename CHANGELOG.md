# Changelog

## 0.6.4 (2027-01-02)

### Features

- schema 3 of the catalog, with help of a value and unit of an amount
- rows with a place for their button, names of long values and a foot in sight
- one look for every list of a text, in two columns when its rows are short
- the name of a unit begins with a letter, and says so in the documents
- say whether an input takes a choice, as an app needs to draw its field
- words of the app after the name of a row, and helps that stay with their field

#### Give a row its button, and a value its name

New in `@nolishido/ui`:

- `FieldRow` takes `labelFor`, which makes the name the label of a field, `labelAfter` for words of the app
  after the name, and a slot `action` for a button at the end of the row.
- The tokens `--field-row-name-width`, `--field-row-value-width`, `--field-row-action-width` and
  `--field-row-step` set the sizes of rows.
- `TextInput` takes `size="short"` for a short value, and keeps the `id` that the app gives.
- `NamedValue` shows a value by its name. A press on the name opens the whole value and a button that copies
  it. In no row or field, what it opens keeps 16 px from the sides of the window.
- `PageFoot` keeps the main button of a long page at the foot of the window, and says that there is more
  below. The token `--page-foot-room`, 7rem, is the room kept over it for what gets the focus.
- Lists of `TextBlock` take the tokens `--list-indent`, `--list-mark-size` and `--list-mark-clip`.

Fields look or work differently, with nothing to change in an app:

- The box of a `TextInput` is 28rem wide at most, with its unit and the button of its help right after it.
- A long unit in a narrow place keeps its words whole.
- A field with no error is 4 px less high.
- A value longer than its box ends with an ellipsis.
- `size` of `TextInput` is now a prop: it no longer reaches the `input`.
- The name of a row that holds a `RadioList` is level with its legend.

So do their helps:

- A help also opens when the pointer rests on its button.
- It opens under its field, or over it with no room under. It opened over its name.
- With `labelledBy`, it opens beside its button when there is room, up to 30rem wide.
- Under its field, when its row, or its place in no row, is under 28rem, it takes the whole width: 432 px in
  a column 27rem wide, where it was 320 px.
- Its sign grows with the text, and its button with it when the sign is larger.

And so do the lists of `TextBlock`:

- Their letters are of 16 px (14), and their words begin 16 px in (20).
- The package draws their dot, in another place than the dot of the browser.
- A row of one line begins 30 px under the one before it (24).
- A list is 12 px under its sentence, as before, and 28 px under a note (12).
- A note is 8 px under its list (12), and begins where the words of the rows begin.
- A sentence is 20 px under a list (12), and 16 px under a note (12).
- Six or more short rows go in two columns when both fit.
- `--text-block-indent` no longer does anything: set `--list-indent`.

`FieldGrid` is deprecated and still works. Use `FieldRow` instead: write a `dl` with one row for each value,
and put its field in the row.

#### Say more about a value, and name its unit

A catalog can have `catalog_schema` 3, with two new members:

- `help`, in a kind or an input: a short text about a value, for who asks to read more.
- `units`, in an input with `counts`: the name of the unit of an amount, by what it counts. Nothing is converted.
  The name begins with a letter and does not end with a space, since it is read beside a number.

`nolishido-pack` gives them with `Catalog::help` and `Catalog::unit`, and a plan of `nolishido-engine` has the new
field `PlannedInput::unit`. An app that shows an amount of a plan has to show its unit beside it:

```rust
match &input.unit {
    Some(unit) => println!("{}: {} {unit}", input.description, input.given),
    None => println!("{}: {}", input.description, input.given),
}
```

`Catalog::takes_a_choice` says whether the kind of an input is a `choice`, in a catalog of any schema.

Update `nolishido-pack` and `nolishido-engine` together. `nolishido-engine` 0.6.3 accepts this version of
`nolishido-pack`, but its plans drop the unit and say nothing.

`@nolishido/pack-sdk` validates catalogs of schema 3. Catalogs of schema 1 and 2 are read as before, and an
earlier version refuses one of schema 3 as `Catalog.UnknownSchema`.

### Fixes

- keep a field, a help and a unit in their place in a narrow row
- what opens stays while it is used, and the foot moves no page
- the name of a row with no field of its own, and the focus of a value in use

## 0.6.3 (2027-01-02)

### Features

#### Keep a sign with its value

An app can set three new custom properties: `--text-block-sentence-size`, `--radio-list-title-width` and
`--select-beside-min`.

With nothing changed in an app, this is what it sees in `@nolishido/ui`:

- The words of a table are 4 px nearer to the side.
- The signs next to a number with its unit stay with it.
- A code longer than its line breaks after a `_`, and what follows it begins a line. A code is one
  word with a `_`, of 200 characters at most, that is no number.
- In a table, an app that cuts each `bdi` now cuts a number with its unit too.
- The name of a select that goes over by itself is 4 px nearer to its control.
- A `RadioList` as wide as its content can be wider, and its second lines go beside.
- A title of a `RadioList` that is over its second line takes the whole row.
- The button of a help moves beside the last word when the name takes several lines.

Three cautions about tables:

- A box of the app that cuts at the very edge of a table cuts the ring of the focus of its first name.
- The ring of a region that scrolls needs 4 px more on that side.
- An app that sets `margin: 0` on a table gets its words 4 px in, and one that sets `width: 100%` gets the
  table 4 px short at its end.

### Fixes

- keep the signs of a value with it, and break a code after a low line
- begin a table with its text, and give lists, selects and helps their room
- cut a code and a number in a cell, and keep a figure whole
- take a run of signs whole, and keep a number in one line of a cell

## 0.6.2 (2027-01-02)

### Features

- make a signing key with a short seed and export it

#### Make a signing key with a short seed

`nolishido-vault` can make a signing key from 16 random bytes and export them, for a program that opens a key only from
such a seed. The private key is the first half of their SHA-512.

- `Vault::make_signing_key_with_short_seed` makes the key, and `Vault::export_short_seed` gives the 16 bytes in a
  `ShortSigningKeySeed`, which is wiped when it is dropped and whose debug text is `[REDACTED]`.
- `VaultError::NoShortSeed` is the answer for a key that was made from 32 bytes.
- The keys that are there do not change. An earlier version refuses a key with a short seed as a corrupt item, and
  leaves it as it is.

## 0.6.1 (2027-01-01)

### Features

- ship type declarations with @nolishido/ui
- put the hint of a field one press away, and draw options with no box
- give the other parts of an app its trust roots
- keep the records of other crates out of the log
- name the app in its dialogs and its tray, and show less in About
- draw text with values, and fields
- draw rows and columns, and ask for their order
- draw a long table by what is in sight, and ask for its pages
- let a notice hold a block of data, and keep a long table still in WebKit

#### Draw the data of an answer

`@nolishido/ui` has three blocks that draw data as it came: `TextBlock` for sentences, lists and notes with
their values, `FieldsBlock` for values beside their names and `TableBlock` for rows and columns. A table of
more than 200 rows scrolls inside itself, draws what is in sight and asks the app for the rows that it lacks,
by pages of 100; it asks for an order and the app makes it. `AppNotice`
has a default slot, drawn after its words, for a block of data. `IconName` has `chevron-up` and `chevrons-up-down`.

The package now depends on `@tanstack/vue-table` and `@tanstack/vue-virtual`. No type of theirs is part of its
API, and there is nothing to change in an app.

#### Give the app its trust roots, and close the log to other crates

The plugin of `nolishido-updater` now manages `RootChain`, so the other plugins of an app, registered after it, have
the trust roots. `RootChain::in_force` gives those that judge now, and the earlier ones, with no network.
`RootChain::newest` asks the release location for the newest ones and fails when it cannot tell that they are the
newest. It blocks: call it from a blocking task. New with them are the types `VerifiedRoots` and `NewestRootsError`.
`TrustRoot`, `TrustRoots` and `VerifiedRoot` of `nolishido-trust` can be cloned.

The log of `nolishido-shell` no longer has the records of other crates, at any level, Tauri's included: it takes those
of the `nolishido` crates and of the crate of the app. A line that a page writes with the `log` command of
`tauri-plugin-log` has the target `webview`, or one that begins with `webview::`, so it is left out too. `log_plugin`
takes the records of the `nolishido` crates alone; the new `log_plugin_for` also takes those of the crate that it is
given.

`nolishido-updater` logs its failures in its own words, by kind, so the log holds no text of the release host, no path
and no text of the system.

#### Put the hint of a field one press away

`TextInput` can keep its hint behind a button: give the button a name with the new prop `hintLabel`. The new
prop `labelAfter` adds words of the app to the label, such as `(optional)`, and the new slot `hint` draws a
hint with parts of its own. `ScreenHeader` takes `describedBy`, the ids of texts that describe its title.

Some parts look different, with nothing to change in an app:

- `RadioList` draws no box around an option, and puts the second line beside the title where there is room.
  The rows reach a little out at each side, so that the radios are in line with the text around the list.
- `SelectField` draws the chosen option with the weight of the others, and its list is as wide as its longest
  option, up to the room of the window, not 24rem.
- `AppNotice` is as wide as what it says, up to the width of its place, not 40rem. A class of the app with a
  `max-width` still sets one.

#### Ship the type declarations of the UI package

`@nolishido/ui` ships type declarations, so an editor and `vue-tsc` know the props, events, slots and exposed
methods of each component, with what each prop is for. The type check of an app can now report a wrong value
of a prop, a missing required prop or a method that is not exposed, which it let pass before. The sources
still ship and are still what an app imports.

The declarations need `moduleResolution: "bundler"`; with `nodenext` they do not resolve.

### Fixes

- keep the title of a screen in its place
- keep the label of a field in the document, and the help in its line
- tell the failures of an update in our own words in the log
- end the name of a column of numbers where its numbers end
- never ask back and forth for two pages in sight
- ask for each page once, and keep values, numbers and focus rings whole
- take a long table to its start in WebKit, and keep a comma with its number
- take the fixed zbus, zvariant and field-offset
- take the fixed field-offset in the lock file of the fuzz targets

#### Draw field rows with no line

A `FieldRow` has less space over and under it and no line under it, so the rows of a list are closer. The line
between two groups of a collapsed sidebar is now of the family of the sidebar (`--color-sidebar-tick` is
`#93a0a2`), with more contrast. There is nothing to change in an app; a look that sets its own value keeps it.

#### Keep the title of a screen in its place

The title of `ScreenHeader` is in the same place with nothing, a note or a control beside it, also when a
control wraps under it. A header with nothing beside its title is 4 px higher.

#### Name the app in its tray

The items of the tray menu are `Show <product name>` and `Quit <product name>`, and the tooltip of the tray at
rest is the product name alone. `tooltip` of `nolishido-shell` gives that name alone for `TrayState::Idle`; the
other states are as they were.

#### Name the app when it offers an update

The dialog that offers an update names the app and the version, and says that the app restarts when the
download ends; the notes of the release follow, as before. When an accepted update is not installed, the dialog
says that the app will offer that version again, and where to get the latest one if this happens again.

#### Show the name and the version in About

The About screen of the Nolishido Core app has the name of the app as its heading and the version under it.
It no longer shows the identifier, nor the label `Product`. When it cannot read them, it says that the version
could not be read.

## 0.6.0 (2026-12-25)

### Breaking Changes

- a rule of an app in no layer wins over the parts.
A FieldRow takes its width from its place and stacks under 28rem.
The attributes of ScreenHeader go to its root.
- an AppButton no longer fills a grid cell or a flex column by
itself. Give it a class with a width of 100% to have that back.

#### Add the controls of a form

`@nolishido/ui` has `TextArea`, `SelectField`, `RadioList`, `FieldGrid`, `AppNotice` and `StatusBadge`, with
the types `SelectOption`, `RadioOption`, `RadioGroup` and `NoticeTone`, and the icon `check`. `TextInput`
also takes `labelLang`, `labelledBy`, `unit`, `hintLang`, `hintLead` and `hintAfter`, and its `label` is
optional. `FieldRow` has `labelLang` and a slot for the value, and its `value` is optional. `ScreenHeader`
has `note` and an `aside` slot. `AppNotice` has a slot `text` and `TextInput` a slot `error`, to draw that
sentence with parts of its own, such as a name in another language. `FieldGrid` lays fields side by side,
with their boxes in line also under names of different lengths. `AppButton`, `TextInput` and `ScreenHeader`
expose `focus()`, and `TextInput` and `TextArea` expose `select()`.

Four things change for an app of today.

**The styles are in the cascade layer `nolishido`, so a rule of an app in no layer wins over the parts.** A
class of yours now restyles a part whatever its specificity. A wide rule, such as a reset, now wins too.

Before, the margin and the look of the parts won over this:

```css
* {
  margin: 0;
}
```

After, put it in a layer that is named before `nolishido`, in a stylesheet that is imported before anything
from `@nolishido/ui`:

```css
@layer reset, nolishido, app;

@layer reset {
  * {
    margin: 0;
  }
}
```

**A `FieldRow` takes its width from its place, and stacks under 28rem.** It no longer gives its width to a
`dl` that is sized by its content, and in a narrow row the value goes under the label.

Before, the `dl` was as wide as its rows:

```css
.details {
  display: inline-block;
}
```

After, give the `dl` a width of its own:

```css
.details {
  display: inline-block;
  width: 100%;
}
```

**An `AppButton` is as wide as its label.** It no longer fills a grid cell or a flex column by itself.

Before, the button was as wide as the column:

```vue
<div class="actions">
  <AppButton label="Renew" />
</div>
```

```css
.actions {
  display: flex;
  flex-direction: column;
}
```

After, give the button a class and that width:

```vue
<div class="actions">
  <AppButton label="Renew" class="wide-button" />
</div>
```

```css
.wide-button {
  width: 100%;
}
```

**An attribute given to `ScreenHeader` goes to its root, not to the `h1`.** This includes `class`, `id` and
`aria-*`.

Before, the `h1` had the class and the `id`:

```vue
<ScreenHeader title="Loans" class="page-title" id="loans-title" />
```

After, the element around the `h1` has them. To style the title, select the `h1` inside, in a style that is
not scoped:

```css
.page-title h1 {
  font-family: var(--font-mono);
}
```

To move the focus to the title, call `focus()` of the component. An `id` that named a region by the title
now names it by the note and the `aside` too: give the region its name with `aria-label`.

### Features

- export a signing key when it is asked for
- add the controls of a form, the notice and the cascade layers
- get nolishido-x402 ready for crates.io
- let an app mark a name inside a notice or an error
- make a button, a badge and a notice as wide as what they say
- add a grid that lines up fields, and select() on the text fields

#### Export a signing key from the vault

`nolishido-vault` can give the secret of a signing key that it keeps, so that its owner has a copy outside the computer.
Whoever has it signs as the owner, for ever.

- `Vault::export_signing_key` gives the 32 bytes of the private key of RFC 8032, after the checks that `sign` makes.
- They come in a `SigningKeySeed`, which is wiped when it is dropped, and whose debug text is `[REDACTED]`.
- No function brings a key in.

#### Publish nolishido-x402

It is on crates.io for the first time. `nolishido-x402` reads what a server asks with status 402 and what it says of a
settlement, by x402 version 2, and writes the message of a payment that somebody else signed. It moves no money and signs
nothing.

### Fixes

- read the numbers of a response the same in every build
- keep the sign of a long error beside its first line
- leave the focus where the app took it when a notice changes region

#### Read the numbers of a response the same in every build

This is about `nolishido-pack` in an app where some crate turns on the feature `arbitrary_precision` of `serde_json`,
which Cargo then turns on for all of them. In any other app nothing changes.

There, a number that is not an integer of 64 bits, such as `0.5`, is now read as in any other build. Before:

- `render_answer` and `readable_response` read it as an object, not as a number.
- It counted as two values, so a response or a manifest with many decimals could be refused for its size.
- A number too large for a double, such as `1e400`, was not refused in a response, nor in a section of the manifest
  whose content is not checked yet, such as `theme`.

## 0.5.1 (2026-12-25)

### Features

- read what a server asks with status 402
- write the message of a payment and read a settlement
- refuse to pay with an entry of another challenge
- send one payment with a request and give the two payment headers of a reply
- end a request that was sent again with a payment and say so in its receipt
- give back a request that its host asks to be paid, and send it once more
- make a signing key, keep it in the keychain and sign with it

#### Keep a signing key in the vault

`nolishido-vault` can make an Ed25519 key, keep it in the keychain of the system and sign with it. Nothing gives its
secret, and there is no backup of it.

- `Vault::make_signing_key` makes the key of a `SigningKeyName` and gives its public key. It never replaces one, but on
  Windows when two processes make the same key at once.
- `Vault::signing_public_key` gives the public key, or says that there is none.
- `Vault::sign` signs the bytes that it is given.
- `VaultError` has `SigningKeyExists`, `MissingSigningKey` and `SigningFailed`.

The README now says that macOS asks for the keychain again after each update of an app that is not signed with Developer
ID.

#### Read what a 402 asks and what a settlement says

`nolishido-x402`, a new library that is not published, reads them by x402 version 2, and writes the message of a payment
that somebody else signed. Nothing in it pays.

#### Send a question again with a payment when its host asks for one

`nolishido-plan-executor` can give back a request that its host answered with 402 and its terms, and send it once more
with a payment that somebody else signed. `PlanExecutor::run` does what it did.

- `PlanExecutor::run_payable` gives an `UnpaidRequest` with the terms, which `run_with_payment` sends once more and
  `UnpaidRequest::into_run` ends with no payment.
- `nolishido-https-client`: a request takes one `payment-signature` header, and a reply gives `payment-required` and
  `payment-response`.
- `nolishido-engine`: `PlannedRequest::finish_paid` ends a request that was sent again with a payment, its receipt says
  so with the new cost `Cost::PaymentSent`, and `PlannedRequest::is_from` says which pack it was planned from.

Nothing here pays, signs, reads the terms or checks that a payment fits them.

### Fixes

- keep the numbers of the errors that were there before
- never replace a key that the keychain did not show

#### Never replace a key that macOS did not show

This is about `nolishido-vault` with the feature `os-keychain` on macOS, until 0.5.0. When macOS cannot open the file of
the keychain at that moment, for example because the process has no file descriptors left, it can answer that there is
no item. If the caller also said that there were no files (`FilesExist::No`) and the file opened again right after, the
vault replaced the master key, and the files made with the old one do not open. `nolishido-store` looks for the files
and says when there are some, and then nothing was replaced. We know of no lost key: we saw it by causing it.

Now the keychain is opened first, and one that does not open is `VaultError::KeychainUnavailable`. macOS holds a
keychain open for some seconds after each use. Then, in a rare case that nobody has seen, it can still answer that there
is no item. The same can happen for an instant while another process writes over that item. A new key is added, and on
macOS it never replaces an item, so nothing is replaced then. The items that exist are read as before, and there is
nothing to do.

- `KeychainStore` has one more function, `add`, with a default. Who implements the trait changes nothing.
- `KeychainError` has `ItemExists`.
- On macOS, `security-framework` takes the place of `apple-native-keyring-store`. When the keychain is locked, macOS
  asks for its password also when there is no item yet.
- On Windows, two processes that make the same key at once can still lose one.

## 0.5.0 (2026-12-24)

### Breaking Changes

- load a pack by its recorded id, version and hash and keep its publisher
- set the rules of ids, hosts, names, legal texts and assets, and the limit of values
- take one signature per key and algorithm in an envelope
- `VersionedItem::Metadata` has the member `key`, and `VersionedItem` has the variant
`SignedPack`.
- a pack with required modules loads only when the request gives them.
- verify_release gives a VerifiedRelease, whose into_update gives the update;
ReleaseCheck takes the kept manifest in place of the offered url and version; UpdatePrompt has
two new required methods, warn_unconfirmed and warn_not_installed.
- a pack whose texts hold an invisible character, or white space other than U+0020,
is refused with `Catalog.Text`, `Member.Name` or `Member.Disclaimer`.
- `validatePack`, `previewAnswer` and `previewRequest` refuse a pack or a catalog
that does not follow these rules, in `catalog_schema` 1 and 2.

#### Add the design system

`@nolishido/ui` is now a design system: design tokens and base styles (light theme only), the Atkinson
Hyperlegible Next and Mono fonts, the components `AppIcon`, `AppButton`, `TextInput`, `FieldRow` and
`ScreenHeader`, and `AppFrame`, the frame of a window with its sidebar. The stylesheet is
`@nolishido/ui/styles.css`.

Breaking: the export `PACKAGE_NAME` is gone, and the package now ships its sources, so an app that uses it
needs Vite with `@vitejs/plugin-vue` and Vue 3.5 or later.

The licence that `@nolishido/ui` declares changes from `MPL-2.0` to `MPL-2.0 AND OFL-1.1 AND ISC AND MIT`,
since it now carries the fonts and the icons of others.

The Nolishido Core app is drawn with it, with an About screen inside the frame. It now opens a light window
whatever the theme of the system, and needs macOS 13.3 or later.

#### Bound the words of a catalog and settle the API of the pack crate

The keywords, the words of the reading aids and the alias names of a catalog have up to 1,048,576 characters in
all. A keyword, an example question and a word of a reading aid have at least one letter. An alias name that is a
value of its kind in another case must stand for that value. A pattern has at most 32 groups one inside another,
and no repetition right after another one. A code such as `\xE9` names only a character outside ASCII. A request is
a `GET` with no body.

A loaded pack gives its API host with `api_host`, and `ApiHost` of `nolishido-trust` gives its text with `as_str`.
The wasm exports of `nolishido-pack` need the feature `wasm-exports`.

Breaking: `validatePack`, `previewAnswer` and `previewRequest` refuse a pack or a catalog that does not follow
these rules, in `catalog_schema` 1 and 2.

#### Limit downloads and confirm every update check

The updater takes up to 1 MiB and 30 seconds for each release document, and for an artifact up to its
signed size, one hour, and 30 seconds without a byte. It follows no redirect.

Every check verifies the release manifest and its timestamp, also when there is no newer version. A failed
check is repeated after an hour, and a random part is added to each wait. A check is confirmed when they
verify and, for a newer version with a target for the platform, the offer matches the manifest. The
updater keeps in `update-record.json`, in the app data directory, the time of the last confirmed check, or
of the start of the count before the first one, and the newest release manifest it has verified. A release
older than that one, while the current `release` keys verify it, or than the running version, is refused.
When no check has been confirmed for 14 days and two in a row have failed, the app tells the user. It also
tells when an accepted update could not be installed.

Root metadata has up to 1 MiB; a publishers list or a registry index up to 8 MiB, and its signatures are
checked before its content is read. A longer one has an `Oversized.` code. Versions seen count per signing
key: the floor is the version that a threshold of the current keys has reached. With no recorded
publisher, a pack seen before is accepted only at the highest version seen, reached by the current keys of
its publisher.

Breaking: `VersionedItem::Metadata` has the member `key` and `VersionedItem` has the variant `SignedPack`:
a store of seen versions keeps one version for each of them; `verify_release` returns a `VerifiedRelease`,
whose `into_update` gives the update or `NotNewer` or `TargetMissing`, and a release older than the
running version is `UpdaterError::Rollback`; `ReleaseCheck` has `kept_manifest` and no `offered_version`
or `offered_url`; `UpdatePrompt` has the methods `warn_unconfirmed` and `warn_not_installed`.
`verify_release` does not look at what the plugin offers, so a caller compares the url and the version
offered with those of the `VerifiedUpdate`. The url of an artifact must answer with the artifact itself,
not with a redirect, and the headers and client options set on the updater plugin do not apply to these
requests.

#### Keep the texts of a pack visible

The texts of a pack hold no invisible character, and U+0020 is their only white space: those of the catalog, in
`catalog_schema` 1 and 2, the name of the pack and its legal text, which keeps its line feeds.
`docs/architecture/catalog-format.md` lists the characters. An answer prints those of a received value as `\u`
escapes; a line feed is still a space, and a tab still a tab.

Breaking: `validatePack` refuses a pack with such a character, with `Catalog.Text`, `Member.Name` or
`Member.Disclaimer`.

#### Read catalogs and guard the text of a person

A catalog may say `catalog_schema` 2, where an input of a question type has three reading aids: `marks`,
`only_marked` and `not_beside`. `nolishido-pack` and `@nolishido/pack-sdk` check them; schema 1 is read as
before.

A checked catalog of `nolishido-pack` can be read: its languages, its scopes and its question types with their
inputs. A loaded pack gives its catalog. `value_text`, `takes_numbers` and `value_names` of a catalog say what
an input takes, and `is_hidden_character` says whether a character is invisible.

A load takes the modules built into the app and refuses a pack that requires another one.

`nolishido-pack` is on crates.io for the first time, as is the new crate `nolishido-engine`. The latter
guards a text that a person writes before anything reads it: `InputGuard` refuses one of over 2,000
characters, one that holds a private key, and one with a character that turns the direction of the text;
`AdmittedText` is the text that passed.

Breaking: `verify_pack` refuses a pack that requires modules until `LoadRequest::with_built_in_modules` gives
them.

#### Set the rules of a pack

Every member of a pack manifest has a rule. Ids and asset names are lower-case names of up to 64
characters. The version goes from 1 to 9007199254740991. A pack names exactly one API host, a lower-case
DNS host name. The name of a pack has up to 100 characters and its legal text up to 20,000, each with a
letter or digit, both in the languages of its catalog. Assets are PNG, JPEG, WebP or SVG images. A
manifest holds up to 200,000 JSON values besides those of its catalog. A breach has a `Member.` code or
`Oversized.Values`.

An envelope has one signature per key and algorithm. `signPack`, `signEnvelope` and `assembleEnvelope` of
`@nolishido/pack-sdk` throw a `TypeError` when a signature is repeated.

`PublisherId` of `nolishido-trust` gives its text with `as_str`.

Breaking: `validatePack` refuses a pack that does not follow these rules, and `nolishido-trust` and
`nolishido-updater` refuse an envelope with a repeated signature.

### Features

- add the design system with tokens, fonts, components and the window frame
- read catalogs of schema 2, with reading aids for the inputs of a question type
- bound trust metadata, verify before reading and count versions per key
- read a checked catalog, and judge the modules a pack requires when it is loaded
- limit the size and time of every download
- add the guard of the text that a person writes
- confirm the release on every check and tell when none is confirmed
- keep the texts of a pack free of invisible characters
- show a load that runs or fails, with a way to try again
- log the unexpected errors of the window without their message
- show an invisible character of the release notes as its code
- refuse a text with a character that turns its direction
- bound the words of a catalog and settle the API of the crate
- name the values of an answer and what an input left out means
- say in a catalog what an amount counts and which inputs the order tells apart
- give what an app shows of a loaded pack and of its catalog
- tell what each part of an answer is and show the whole response
- refuse reading aids that could place a value wrong
- plan a question and show what will be sent before anything is
- read pack and key ids as text
- end a plan in an answer or a failure, with a receipt
- judge the address and the IP addresses of a request
- let a program read the most bytes that a pack may have
- send one request and read its reply within its limits
- ask a fixed host, or one that data names
- give each request a thread of its own
- tell which pack a plan is from and which replies need their body
- send the one request of a plan over HTTPS and end its run
- publish the https client and the plan executor
- write files through to the drive and let new ones shrink
- refuse in migrations what could write in clear or change the key
- make a vault with two arguments and add a README to each crate
- publish the vault and the store

#### End a plan in an answer and a receipt

`nolishido-engine` takes the reply to the request of a plan and gives a `Run`: an answer or a failure, and a receipt.

- `PlannedRequest::finish` uses the request up. It takes an `HttpReply`, or a `NoReply`, and the time.
- Only a reply of status 200 and type `application/json`, of up to 1,048,576 bytes, is read. Any other is a `Failure`
  with a code, and with the status or the seconds to wait when the reply gives them. No text of an error is given.
- `Answered::detail` gives what follows the lines in each `Mode`, and nothing is asked again.
- A `Receipt` holds the pack, the question type, the time and each request with its host, its path without the query,
  whether it gave an answer, and its cost. It is a note for its owner, not a proof.

#### Say in a catalog what its values are and how its inputs are read

A catalog with `catalog_schema` 2 has four more optional members, which `nolishido-pack` and
`@nolishido/pack-sdk` check. Schema 1 refuses them, and none changes a request or a line of an answer.

- `label`, in a value of an answer: its name for people, of up to 100 characters with a letter.
- `when_left_out`, in an input that is not required: what is asked when it gets no value, of up to 200 characters
  with a letter.
- `counts`, in an input that takes one number: the input before it whose value it is an amount of. A required input
  counts only a required one.
- `by_order`, in a question type: the inputs whose values can be told apart by their order alone, named in the order
  of the inputs. None of them needs a mark, has `counts` or takes a list.

`TypeInput::when_left_out`, `TypeInput::counts` and `QuestionType::by_order` read them from a checked catalog.

#### Plan a question before anything is sent

`nolishido-engine` makes the plan of a question: what a person sees before its request is sent.

- `Engine` is built with an `InputGuard` and the `ValueCheck`s of a build, and `modules` gives the ids of both, for the
  load of a pack.
- `Engine::plan` takes a loaded pack and a `PlanRequest`. It judges every value: with the guard, for characters that
  are not seen, by the rules of the catalog, for amounts with nothing to count, and with the checks whose module the
  pack requires. A `PlanRefusal` has a code and the name of the input, and holds nothing of a value.
- A `Plan` shows the pack, the question type, each value as given and as sent, what was left out, the full address and
  the cost. It gives one `PlannedRequest`, and neither can be copied.

It sends nothing. The crate exports the types of `nolishido-trust` that a plan shows.

#### Publish nolishido-https-client and nolishido-plan-executor

Both are on crates.io for the first time. `nolishido-https-client` has two HTTPS clients whose rules cannot be turned
off: one for a host that the build names, and one for a host that comes in data.

#### Publish nolishido-vault and nolishido-store

Both are on crates.io for the first time. `nolishido-vault` keeps master keys in the OS keychain and derives the key of
each file. `nolishido-store` opens one encrypted SQLite file per module and runs its migrations.

#### Read pack and key ids as text

`PackId` and `KeyId` of `nolishido-trust` give their text with `as_str`, as `PublisherId` does, so an app can
write down the versions it has seen.

#### Read the limit of a pack

`MOST_PACK_BYTES` of `nolishido-pack` is the most bytes that a signed pack may have, so a program can stop a
download there.

#### Read what a loaded pack says

`nolishido-pack` gives what an app shows of a pack and of a checked catalog.

- `VerifiedPack`: `name`, `legal_text` and `required_modules`.
- `Catalog`: `language`, `topics`, `profiles`, `hint`, `example` and `name_of`.
- The new `Topic`, `Profile` and `Mode`; `title` in `Scope` and `QuestionType`; `examples`, `topic`, `profiles` and
  `routes` in `QuestionType`; `description` and `is_sent` in `TypeInput`.

A text is read in a language that the catalog declares, spelled as it spells it. `PackId` and `ModuleId` of
`nolishido-trust` give their text with `as_str`.

#### Refuse `ATTACH` in a migration, and make a vault with two arguments

`nolishido-store`:

- A migration that runs `ATTACH` fails, as a statement of the connection does. Before, it could write a file that was not
  encrypted.
- The connection and the migrations refuse, when they are given a value, `PRAGMA temp_store`, every pragma of SQLCipher
  whose name begins with `cipher_`, and its other pragmas for the key, such as `key`, `rekey` and `kdf_iter`. Some of them
  could write in clear, and others left files that did not open again.
- Two opens of the same file at once run each pending migration once. Before, the second could run it again.
- `StoreConnection` no longer prints the path of its file with `Debug`.
- The feature `backup` of `rusqlite` is no longer on.

`nolishido-vault`:

- `Vault::new` takes the bundle id and the keychain. `RandomBytes`, `AwsLcRandomBytes` and `FileKey::new` are not public
  any more.

`OsKeychain`, `Store` and `StoreError::Migration` are `#[non_exhaustive]`. Each crate has a README.

#### Send the request of a plan to the host of its pack

`nolishido-plan-executor`, a new library, takes a plan and ends its run.

- `PlanExecutor::run` asks the host of the pack once, with the address that the plan showed, over the rules of
  `nolishido-https-client`, and reads the body only when it is used.
- A plan made from other signed bytes than those of the pack just loaded is not sent.
- A failure of the connection ends the run too, with a receipt that says whether the request may have left.

#### Show and log what fails in the window

`@nolishido/ui` has `LoadNotice`: it says that a load runs or has failed, with a button to try again. The text of
a running load shows after half a second. Its types are `LoadState` and `LoadTexts`.

`nolishido-shell` has the command `report_ui_error`, for the errors of a window that no code handles. It takes the
kind of the error, its source and its place, with no field for its message, and writes up to 100 in each run of
the app. An app that wants it declares it in `build.rs` and grants `allow-report-ui-error`. As with `app_info`, an
app that lists no commands in `build.rs` lets every window of its own pages call it.

Nolishido Core shows when its About screen is loading, and offers to try again when it fails. It writes to its log,
once in a run, each different error that no code handles, and each one of its own code that makes a load fail: its
kind, from a closed list, its source and its place.

#### Show the invisible characters of the release notes

The update prompt shows an invisible character of the release notes as its code, such as `\u{202e}`, and does
the same with any white space but a space, a tab or a line feed. A carriage return before a line feed is left
out. Such a character does not stop the update. `VerifiedUpdate::notes` gives that text, also to a caller of
`verify_release`; `ReleaseManifest::notes` gives it as signed. `nolishido-trust` has `is_hidden_character`,
and `nolishido-pack` gives it too.

#### Tell what each part of an answer is, and show the whole response

`nolishido-pack` gives the parts of each line that `render_answer` prints, so an app can keep what was received apart
from the words of the pack. No line changes.

- `AnswerLine::Text` has `pieces`, a list of the new `LinePiece`: `Words` of the pack, or a `Value` with its label,
  the path it was read from, its text and its `ValueForm` (`Number`, `Text` or `Missing`). Joined, they are the line.
- `is_row` says whether the line is one item of a list.
- `readable_response` gives the JSON of a response with one member in each line and nothing hidden in it, up to
  4,194,304 bytes. It reads back as the same values.

`AnswerLine` can be cloned, and `PreviewError` can be cloned and compared.

#### Tell which pack a plan is from, and which replies need their body

`nolishido-pack` and `nolishido-engine` tell a program that sends the request of a plan what it has to know.

- `VerifiedPack::is_same_as` says whether two loaded packs came from the same signed bytes. The same content signed
  again is another pack.
- `Plan::is_from` says whether a plan was made from a loaded pack, so a plan that waited can be made again after an
  update.
- `HttpReply::needs_body` says, from the status and the type, whether the body of a reply is read, and
  `HttpReply::with_body` adds it later.
- `NoReply::BodyTooLong` ends a run whose reply had a body over the limit, as `Run.TooLarge`.

#### Write store files through to the drive, and let them shrink

`nolishido-store` opens each file with `PRAGMA fullfsync`, so on macOS a commit ends when the drive has written it.
Each commit takes longer there, about 20 ms: write many rows in one transaction.

A file that it creates can give back the disk space of what is deleted from it, with `PRAGMA incremental_vacuum`, when
its module asks for it; the file shrinks at the next checkpoint. A file made before opens as before.

### Fixes

- run each migration once when two opens happen at once

## 0.4.0 (2026-12-22)

### Breaking Changes

- validatePack refuses packs that it accepted before, such as one whose catalog is
an empty object.

#### Check the catalog of a pack

`validatePack` of `@nolishido/pack-sdk` is stricter: it now checks the `catalog` of a pack manifest with the
rules of `catalog_schema` 1, and refuses a pack whose catalog breaks one with a `Catalog.` code and the
place of the fault (`at`). A pack with an empty catalog, accepted before, is refused. A few refusals for what a
catalog holds (128 levels of nesting, a number such as `1e400`, a text that cannot be decoded) move from
`Malformed.Shape` to a `Catalog.` code.

### Features

- parse and validate pack catalogs and build the verifier wasm for size
- render answers from a response, with spending limits and the fields of a type
- check the inputs of a question and build its one request
- preview the answers and requests of a catalog in the pack SDK
- limit the length of catalog paths and language tags
- check the catalog of a pack when it is installed, loaded or validated

#### Preview answers and requests in the pack SDK

`@nolishido/pack-sdk` gains `previewAnswer` and `previewRequest`: from a catalog, inputs and a recorded
response body, they give the answer and the request of a question type with the app's own Rust code
compiled to wasm. A preview needs no network. A refusal is a `PreviewError` with a stable `code` and,
when there is one, the place of the fault in the catalog (`at`) or the name of the input (`input`). The format of
`catalog_schema` 1 does not change, and a new one gets a new number.

### Fixes

- refuse null in place of optional members

#### Refuse null in place of an optional member

An explicit `null` is now refused as malformed in place of an optional member of root metadata (`registry_url` and the roles
`publishers`, `registry`, `release`, `licence` and `timestamp`) and of a pack manifest section (`identity`, `catalog`, `api`,
`disclaimer`, `theme`, `companion`, `blocks`, `entity_kinds`, `onboarding`, `required_modules` and `assets`). This affects
`nolishido-trust` and the verifier of `@nolishido/pack-sdk`, where a required section given as `null` is now `Malformed.Shape`
instead of `MissingSection`.

## 0.3.1 (2026-12-21)

### Features

- check and install signed updates
- release guard check for test build markers, the root key id and workflow secrets
- publish nolishido-trust and nolishido-updater

#### Check and install signed updates

Add the nolishido-updater crate: it verifies a release manifest and its timestamp against the primary
root, keeps the rotated root chain on top of the embedded root, and checks a downloaded artifact against
the manifest before it installs. The trust crate exposes `Version::get`, `lowercase_hex` and
`sha256_from_lowercase_hex` publicly.

#### Publish nolishido-trust and nolishido-updater

The trust and updater crates are published on crates.io next to the shell. The public enums of
nolishido-trust that may grow, all but `HostAnswer`, are `#[non_exhaustive]`.

### Fixes

- give the end-to-end updater build serde_json for the generated context

## 0.3.0 (2026-12-20)

### Breaking Changes

- add the timestamp role as a sixth primary role never delegable by third-party roots

### Features

- add signEnvelope and the host-agnostic envelope subpath

## 0.2.0 (2026-12-20)

### Breaking Changes

- remove the deprecated PACKAGE_NAME export

## 0.1.11 (2026-12-20)

### Features

- read and write keychain items through the OS keychain with local persistence on Windows
- master keys in the OS keychain and HKDF file key derivation (#23)
- record the cipher format version per file in the keychain item (#26)
- open one encrypted SQLCipher file per module through the vault (#27)
- run each module's migrations in order, one transaction per step (#28)
- log through the log facade without key material (#30)

## 0.1.10 (2026-12-19)

### Features

- redact file keys and keychain secrets in Debug and Display (#20)

## 0.1.9 (2026-12-19)

### Features

- scaffold the vault and store crates with the vault ports and types (#18)

### Fixes

- list the vault and store crates in the release-file table

## 0.1.8 (2026-12-19)

### Features

- validate signed packs with the wasm verifier (#16)

## 0.1.7 (2026-12-19)

### Features

- sign packs in the DSSE envelope with Ed25519 and ML-DSA-65 (#14)

## 0.1.6 (2026-12-19)

### Features

- verify and install signed packs against the trust chain (#12)

## 0.1.5 (2026-12-18)

### Features

- add trust roots with scoped third-party import and list rotation
- trust roots with scoped third-party import and list rotation (#10)

## 0.1.4 (2026-12-18)

### Features

- verify the publishers list and the registry index
- refuse expired metadata at the acquisition gate
- refuse metadata rollback and enforce embedded minimum versions
- bind the registry index to the acquired publishers list
- verify and acquire the publishers list and the registry index (#8)

### Fixes

- keep the highest seen version when records arrive out of order

## 0.1.3 (2026-12-18)

### Features

- verify self-signed root metadata
- rotate root metadata from version N to N+1
- verify and rotate root metadata (#6)

### Fixes

- accept the envelope and root metadata only as JSON objects

## 0.1.2 (2026-12-18)

### Features

- scaffold the nolishido-trust crate
- declare the trust ports and domain types
- scaffold nolishido-trust with its ports (#2)
- verify the signed envelope shape and signatures
- require both hybrid signatures per key
- refuse small-order Ed25519 public keys
- count distinct role keys toward the threshold
- verify the signed envelope (#5)

### Fixes

- validate knope on the pull request branch tip
- validate knope on an ephemeral local branch

## 0.1.1 (2026-12-18)

### Fixes

#### Expand the package READMEs

Rewrite the READMEs of nolishido-shell, @nolishido/ui and @nolishido/pack-sdk and add package metadata.

## 0.1.0 (2026-12-17)

Initial public release of the core zone under MPL-2.0.
