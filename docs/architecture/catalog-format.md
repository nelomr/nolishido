# Catalog format

Read when: writing the catalog of a pack, or changing what a catalog may hold or how it is read.

The catalog is the `catalog` member of a [pack manifest](pack.md). It lists question types: which inputs
each takes, which request it sends and how its answer reads. It is data only. `validatePack` checks it,
and so does the app each time it installs or loads a pack: after the number of values, the shape, the
required sections and the assets of the manifest, and before the
[rules of its members](pack.md#rules-of-the-members), so a pack with an earlier fault keeps that fault's
code. The [pack SDK](../../packages/core/pack-sdk/README.md) previews the answer and the request of a type
from the catalog on its own, as a JSON file.

The examples come from a sample catalog of a library:
[sample_catalog.json](../../crates/core/pack/tests/golden/sample_catalog.json), with its expected
[answers and requests](../../crates/core/pack/tests/golden/sample_previews.json).

## The format

- All members are required unless marked `?`. A member the format does not define, one where it has no
  meaning, a repeated name, `null`, a value of another JSON type and an object written as an array are
  refused.
- No list is empty, but the `inputs` of a type. `words`, `tables`, `kinds`, `aliases` and `values` may
  be empty objects, unless a rule below needs an entry.
- `L` is a text per language: an object whose keys are exactly the catalog's `languages`. `[L]` is the
  same with a non-empty list of texts for each language; only in a [reading aid](#reading-aids) may a
  list be empty.
- A character is a Unicode scalar value. Printable ASCII is U+0020 to U+007E, the space included.
- Shapes of ids, names, paths, tags and routes are in [Shapes](#shapes); every number is in
  [Limits](#limits); the code of each refusal is in [Rules and codes](#rules-and-codes).

### Catalog

| Member           | Type                   | Meaning                                                         |
| ---------------- | ---------------------- | --------------------------------------------------------------- |
| `catalog_schema` | integer                | The version of this format: `1`, `2` or `3`                     |
| `languages`      | list of tags           | The languages of every text; the first is the default           |
| `words`          | {id: `L`}              | Words an answer prints: the five fixed ones and any it declares |
| `tables`?        | {id: {value: `L`}}     | Texts for values of a response                                  |
| `kinds`          | {id: [kind](#kinds)}   | The forms an input value can take                               |
| `scopes`?        | list of `scope`        | Parts of the subject a question can be limited to               |
| `topics`         | list of `topic`        | Headings for question types                                     |
| `profiles`       | list of `profile`      | Kinds of user that question types are chosen for                |
| `types`          | list of [type](#types) | The question types                                              |

| Object    | Members                                              |
| --------- | ---------------------------------------------------- |
| `scope`   | `id`, `title` `L`, `keywords` `[L]`                  |
| `topic`   | `id`, `title` `L`                                    |
| `profile` | `id`, `title` `L`, `description` `L`, `default_mode` |

`default_mode` is `minimal`, `balanced` or `extended`. `keywords` and `examples` hold words or phrases;
how the app finds them in a question is not part of the format. Each has at least one letter: as a keyword,
a number alone would take the place of an amount.

`catalog_schema` is read first. `1`, `2` and `3` are known. `2` is `1` with the
[reading aids](#reading-aids) of an input, its [`when_left_out` and `counts`](#inputs), the
[`by_order`](#types) of a question type and the [label](#labels) of a value. `3` is `2` with
[`help` and `units`](#help-and-units). Another integer, negative ones
included, is refused as `Catalog.UnknownSchema` before any other member is judged. A missing one, `-0`, or a
number with a fraction or an exponent is `Catalog.Shape`. A change of member or of meaning is a new number.

Accepted on purpose: a topic, profile, scope, kind, table or word that nothing uses, a repeated keyword
or example, and the same route twice in a listed-only type. In the reading aids also: a word in upper
case, with a space at an end or twice in a list, a mark shared by two inputs or two types, and
`only_marked` without `marks`. And in [`units`](#help-and-units), an `of` that fits no value of what is
counted: nothing tells the publisher, and the number then reads as whole units.

### Languages and words

Another language needs only its tag in `languages` and one more key in each text.
The format names no language. Every `L` and `[L]` has all the declared languages, spelled the same, so an
answer never mixes two.

```json
"states": { "on_loan": { "en": "On loan" }, "on_shelf": { "en": "On the shelf" } }
```

`words` must hold `yes`, `no`, `none`, `not_available` and `list_separator`. Other words are the units
and the words for `null` that values name.

### Kinds

| `is`      | Own members                 | A value fits when                                |
| --------- | --------------------------- | ------------------------------------------------ |
| `pattern` | `pattern`, `aliases`?       | The [pattern](#patterns) matches the whole value |
| `choice`  | `values` [text], `aliases`? | It is one of `values`                            |
| `integer` | `min`, `max`                | It is ASCII digits from `min` to `max`           |
| `decimal` | none                        | It is ASCII digits with an optional fraction     |

Every kind also has `hint` `L` and may have `example` and, in `catalog_schema` 3, [`help`](#help-and-units). `aliases` is {name: value}: a name a user may type
that stands for a value. The values of a `choice` are distinct. `min` is not over `max`. The `example` and
every alias target must fit the kind; the `example` may also be an alias name. An alias name the kind
accepts must have that same text as target, so no alias replaces a valid value. Nor does it take the place
of one in another case. When a `choice` or a `pattern` accepts the name with the case of ASCII letters
ignored, its target is that same text but for the case: with the values `LAW` and `ART`, `law` can only
stand for `LAW`.

```json
"branch": { "is": "choice", "values": ["central", "north"], "aliases": { "Main Desk": "central" },
  "hint": { "en": "A branch of the library" }, "example": "central" }
```

### Types

| Member         | Type                           | Meaning                                         |
| -------------- | ------------------------------ | ----------------------------------------------- |
| `id`           | id                             | The name of the question type                   |
| `topic`        | id of a topic                  |                                                 |
| `scope`?       | id of a scope                  |                                                 |
| `profiles`     | list of profile ids            | Each once                                       |
| `title`        | `L`                            |                                                 |
| `examples`     | `[L]`                          | Example questions                               |
| `keywords`     | `[L]`                          |                                                 |
| `inputs`       | list of [input](#inputs)       | The values the question takes; may be empty     |
| `by_order`?    | list of names of inputs        | The inputs whose values their order tells apart |
| `routes`       | list of [route](#routes)       |                                                 |
| `listed_only`? | boolean                        | `false` when left out                           |
| `answer`?      | list of [block](#blocks)       |                                                 |
| `refusals`?    | list of [rule](#refusal-rules) |                                                 |

A type is one of two things. An **answered** type has exactly one route and an `answer`. A **listed-only**
type has `listed_only: true`, one or more routes to show, and no inputs, `answer` or `refusals`; it has no
request and no answer.

```json
{
  "id": "room-booking",
  "topic": "visits",
  "profiles": ["reader"],
  "title": { "en": "Booking a study room" },
  "examples": { "en": ["How do I book a study room?"] },
  "keywords": { "en": ["study room"] },
  "inputs": [],
  "routes": ["/v1/rooms", "/v1/rooms/{room}/bookings"],
  "listed_only": true
}
```

`by_order`, in `catalog_schema` 2 and 3, names two or more inputs of the type, each once. It says that the order
in which a question gives their values is enough to know which value goes to which input: each value is of the
first name that can take it and has none yet, required or not. The names are in the order of `inputs`, though
other inputs may stand between them. None is of an input that is `only_marked` or has `counts`, since the order
never fills it, nor of one with `max_items`, since nothing says where its list ends and the next value begins.
The list of names is one for all languages: when one of them says the values the other way round, write
[marks](#reading-aids) instead. Without `by_order` the order says nothing, and an app that cannot tell two
values apart should ask. It changes no request. For a type that moves a copy between two branches, with the
inputs `from` and `to`:

```json
"by_order": ["from", "to"]
```

### Inputs

| Member           | Type             | Meaning                                                  |
| ---------------- | ---------------- | -------------------------------------------------------- |
| `name`           | name             | Unique in its type                                       |
| `kind`           | id of a kind     |                                                          |
| `required`       | boolean          |                                                          |
| `description`    | `L`              |                                                          |
| `send`?          | `send`           | Where the value goes in the request                      |
| `max_items`?     | integer          | Its presence makes the value a [list](#values-of-inputs) |
| `when_left_out`? | `L`              | What is asked, for people, when the input gets no value  |
| `counts`?        | name of an input | The input whose value this one is an amount of           |

An input of a `catalog_schema` 2 or 3 catalog may also have [reading aids](#reading-aids), and one of `3`
a [`help` and `units`](#help-and-units).

`send` has `in` (`path` or `query`), `name` (the name in the request, the wire name) and, optionally,
`split`, an object of `at` (one printable ASCII character) and `rest` (a wire name). Wire names are unique in the path
and in the query of a type, `rest` included.

An input must be sent or be compared by a [refusal rule](#refusal-rules). A path input is `required` and
takes one value. A `split` is only for a query input of a `pattern` kind that takes one value.

```json
{
  "name": "copy",
  "kind": "copy",
  "required": true,
  "description": { "en": "The copy to find" },
  "send": { "in": "query", "name": "code", "split": { "at": ".", "rest": "shelf" } }
}
```

`when_left_out` is only for an input that is not `required`, in `catalog_schema` 2 and 3. It is a
[safe text](#safe-texts) of up to 200 characters with a letter, and it changes no request and no answer. Write
what the API does with no value, so a person can see what the question then covers. For the input `most` of
`branch-loans`:

```json
"when_left_out": { "en": "Loans of any balance" }
```

`counts`, in `catalog_schema` 2 and 3, says what an amount is of. The input that has it takes one
[number](#reading-aids) and no list. The one it names is another input of the same type, stands before it, and
takes one value that is no number. No two inputs count the same one. A `required` input counts only a
`required` one: with the other left out, its number would be of nothing. The number is in the unit that people
say with what is counted; when the request takes another unit, name it with
[`units`](#help-and-units) (schema 3) and see [Reading aids](#reading-aids). It changes no
request. In a type that asks for some copies of a book, with the input `book` before it:

```json
{
  "name": "copies",
  "kind": "number",
  "required": false,
  "description": { "en": "How many copies to set aside" },
  "send": { "in": "query", "name": "copies" },
  "counts": "book"
}
```

### Reading aids

Three members of an input, in `catalog_schema` 2 and 3, that help an app take the value of an
input from a question. They change no answer, no request and no check of a given value.

| Member         | Type    | Meaning                                                                       |
| -------------- | ------- | ----------------------------------------------------------------------------- |
| `marks`?       | `[L]`   | Words that, right before a value of a question, point it at this input        |
| `only_marked`? | boolean | `true`: a question gives this input a value only right after one of its marks |
| `not_beside`?  | `[L]`   | Words that, next to a number, say that it is no value of this input           |

`marks` and `not_beside` have every declared language. The list of a language may be empty, when it has no
such word, but not the lists of all of them. A word is a [safe text](#safe-texts) with a letter. A mark
comes before its value. Never write a unit, such as `days`, as a mark or as a keyword: in a question with
two numbers, each could be read as the other. There is one exception: an amount with [`counts`](#inputs)
that the request takes in a unit that people do not say, such as a weight in grams of what is asked for by
the box. Its input is `only_marked`, and its marks name that unit, or it has no marks when the unit depends
on the value that is counted; then no question fills it, and the app asks. No check can tell a unit. Before schema 3
the format has no member for the unit of a number, so an app that meets one should ask; in `3`,
[`units`](#help-and-units) names it. An input takes numbers
when its kind is `decimal` or `integer`, or is a `pattern` whose `example`, or the value the example stands
for, is ASCII digits with an optional fraction; so a pattern for numbers has a number as `example`.
`not_beside` only matters for an input that takes numbers, and is accepted on any other. In schema 1 each of
the three members is `Catalog.Shape`.

A whole catalog with the three:

```json
{
  "catalog_schema": 2,
  "languages": ["en"],
  "words": {
    "yes": { "en": "Yes" },
    "no": { "en": "No" },
    "none": { "en": "none" },
    "not_available": { "en": "not available" },
    "list_separator": { "en": ", " }
  },
  "kinds": {
    "card": { "is": "pattern", "pattern": "[A-Z]-[0-9]{4}", "hint": { "en": "A library card" } },
    "amount": { "is": "decimal", "hint": { "en": "An amount of money" } }
  },
  "topics": [{ "id": "loans", "title": { "en": "Loans" } }],
  "profiles": [
    {
      "id": "reader",
      "title": { "en": "Reader" },
      "description": { "en": "Borrows books" },
      "default_mode": "minimal"
    }
  ],
  "types": [
    {
      "id": "card-penalty",
      "topic": "loans",
      "profiles": ["reader"],
      "title": { "en": "Penalty of a card" },
      "examples": { "en": ["Is the penalty of card A-1044 over 2.50?"] },
      "keywords": { "en": ["penalty"] },
      "inputs": [
        {
          "name": "card",
          "kind": "card",
          "required": true,
          "description": { "en": "The library card" },
          "send": { "in": "query", "name": "card" },
          "marks": { "en": ["card"] },
          "only_marked": true
        },
        {
          "name": "most",
          "kind": "amount",
          "required": false,
          "description": { "en": "The most you accept to owe" },
          "send": { "in": "query", "name": "most" },
          "not_beside": { "en": ["cents"] }
        }
      ],
      "routes": ["/v1/penalties"],
      "answer": [
        {
          "text": { "en": "Penalty: {total}" },
          "values": { "total": { "path": "total", "as": "text" } }
        }
      ]
    }
  ]
}
```

### Help and units

Two members of `catalog_schema` 3. Neither changes an answer, a request or the check of a value.

| Member   | Where                  | Is                                      | Use it                                                      |
| -------- | ---------------------- | --------------------------------------- | ----------------------------------------------------------- |
| `help`?  | A kind or an input     | `L`, up to 200 characters with a letter | For a short text that a person opens only when they need it |
| `units`? | An input with `counts` | A list of units, in order, not empty    | When the number of an amount is not in the whole unit       |

Write a `help` for what a person may not know, such as where to find a code. Never repeat the `description`
of the input, which names it, or the `hint`, which says what form a value takes. With nothing more to say,
leave it out.

The help of an input is its own, else that of its kind, else none. So write it in the kind, and in an input
only when that one needs other words. A kind whose help does not suit one of its inputs leaves it out, and
the others give it.

A unit is `name` (`L`, up to 40 characters with a letter) and `of`? (the id of a kind). The unit of an amount
is the first of the list whose `of` takes the counted value as it is sent, or that has no `of`. So only the
last entry may lack `of`. A name from `aliases` is looked at by the value it stands for. With no such entry,
or no `units`, the number is in the whole unit of what is counted. Nothing is converted: the format does not
say how many of one unit are in another, and the number sent is the number given.

The name of a unit begins with a letter, but not with one that is also a number, such as `Ⅷ`, and does not
end with a space: beside `1`, the name `000 sheets` would read as `1 000 sheets`.

Here a library asks for copies of a book, counted whole, or volumes of a journal:

```json
"kinds": {
  "item": { "is": "pattern", "pattern": "[0-9]{13}|J-[0-9]{4}", "hint": { "en": "An ISBN or a journal code" },
    "help": { "en": "It is under the bar code on the back." } },
  "serial": { "is": "pattern", "pattern": "J-[0-9]{4}", "hint": { "en": "A journal code" } },
  "count": { "is": "integer", "min": 1, "max": 99, "hint": { "en": "A whole number" } }
}
```

```json
"inputs": [
  { "name": "item", "kind": "item", "required": true, "description": { "en": "What to set aside" },
    "send": { "in": "query", "name": "item" } },
  { "name": "copies", "kind": "count", "required": true, "description": { "en": "How many" },
    "send": { "in": "query", "name": "copies" }, "counts": "item",
    "units": [{ "of": "serial", "name": { "en": "volumes" } }] }
]
```

With `J-0042` the unit of `copies` is `volumes`; with an ISBN there is none.

### Routes

A route is one or more segments, each after `/`. A segment is a `{name}` placeholder or fixed text (see
[Shapes](#shapes)). No placeholder repeats. In an answered type the placeholders are exactly the wire names
of its path inputs. In a listed-only type they are only shown.

### Blocks

An `answer` is a list of blocks. Each gives lines, in order.

| Member         | Type             | Meaning                                                                  |
| -------------- | ---------------- | ------------------------------------------------------------------------ |
| `text`         | `L`              | A template: text with `{name}` placeholders                              |
| `values`?      | {name: value}    | What each placeholder prints                                             |
| `if_present`?  | path             | No line when the response lacks this member; `null` counts as present    |
| `rows`?        | path             | One line per item of the array at this path                              |
| `from`?        | `start` or `end` | Only with `rows`; which end the shown rows come from. `start` by default |
| `unavailable`? | `L`              | Only with `rows`; the line when the member is not an array               |

A placeholder is `{`, a name and `}`, read once from the left, and may repeat. A brace that is not part of
one is refused. Only the `text` of a block and of a `group` is a template; `unavailable` and every other
text are plain. In each language the placeholders of a template are exactly the names of its `values`.

### Values

| Member   | Type         | Meaning                                                             |
| -------- | ------------ | ------------------------------------------------------------------- |
| `path`   | path         | What to read, from the response, or from the item in a `rows` block |
| `as`     | format       | How to print it, below                                              |
| `else`?  | path         | Read when the first member is absent, `null` or of the wrong type   |
| `null`?  | id of a word | The word printed for `null`                                         |
| `label`? | `L`          | The name of the value for people, see [Labels](#labels)             |

| `as`    | Own members          | Reads            | Prints                                               |
| ------- | -------------------- | ---------------- | ---------------------------------------------------- |
| `text`  | `unit`? word id      | string or number | It, then the unit                                    |
| `flag`  | none                 | boolean          | The word `yes` or `no`                               |
| `words` | `table`? table id    | string           | The table's text, else the string with `_` as spaces |
| `name`  | `table`, `before`?   | string           | The table's text, else the string as received        |
| `list`  | `table`?, `before`?  | array            | The items, joined by the word `list_separator`       |
| `group` | `text` `L`, `values` | all but `null`   | Its own template                                     |

`before` is one printable ASCII character: only the part of the string before the first one is looked up,
and the rest is kept. A `list` takes `before` only with `table`. The values of a `group` are not groups,
and are read from the same place as the group, not from the member at its `path`.

```json
"rooms": { "path": "rooms", "as": "list", "table": "rooms" }
```

```json
"penalty": { "path": "penalty", "as": "group", "null": "none", "text": { "en": "{total} since {since}" },
  "values": { "total": { "path": "penalty.amount", "as": "text" },
    "since": { "path": "penalty.since", "as": "text" } } }
```

### Labels

A value of a block may have a `label` in `catalog_schema` 2 and 3: in a text block, in a `rows` block and in the
`answer` of a [refusal rule](#refusal-rules). A `group` may have one, for the group as a whole, but not the
values inside it. A label names what the value is, for an app that shows it apart from its line. It is a
[safe text](#safe-texts) of up to 100 characters with a letter: a number alone, beside a value, would read
as data. No line of an answer prints it: the [piece](#pieces-of-a-line) of the value gives it. A screen sets
the label apart from the value, so that no one reads the two as one text.

```json
"due": { "path": "due", "as": "text", "label": { "en": "Day to return it" } }
```

### Refusal rules

A rule replaces the answer with its own blocks when a limit the user gave is passed.

| Member   | Type            | Meaning                                                     |
| -------- | --------------- | ----------------------------------------------------------- |
| `over`   | `path`, `input` | The member of the response, and the input holding the limit |
| `answer` | list of blocks  | What is said instead                                        |

The input is of a `decimal` or `integer` kind and takes one value. The rule applies when the input was given
and the member is greater than it, or cannot be compared: the member is missing, or the member or the input
is not a plain decimal (an optional `-`, ASCII digits and an optional fraction). The comparison is exact,
digit by digit: a string by its own digits, a number by the text the answer would print. The first rule
that applies wins.

```json
"refusals": [ { "over": { "path": "balance", "input": "most" },
  "answer": [ { "text": { "en": "Your balance of {balance} is over your limit" },
    "values": { "balance": { "path": "balance", "as": "text" } } } ] } ]
```

## Shapes

| What                                        | Shape                                                                                               |
| ------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| id (of words, tables, kinds and list items) | `[a-z0-9][a-z0-9._-]*`, unique in its list                                                          |
| name (input, value, wire parameter)         | `[A-Za-z][A-Za-z0-9_]*`                                                                             |
| language tag                                | 2 or 3 letters, then any `-` subtags of 2 to 8 letters or digits; no two equal when case is ignored |
| path                                        | `.` (the value itself), or member names of `[A-Za-z0-9_-]` joined by `.`; no indexes                |
| fixed route segment                         | `[A-Za-z0-9._~-]+`, but not `.` or `..`                                                             |
| `before`, `at`                              | One printable ASCII character                                                                       |

Alias names are unique in their kind when ASCII case is ignored.

## Safe texts

Every text has 1 to 1,000 characters: texts per language, the words of a [reading aid](#reading-aids)
included, choices, alias names and targets, table keys and examples. A [label](#labels), a
[`when_left_out`](#inputs), a [help and the name of a unit](#help-and-units) are shorter. Where a text needs a letter, it is one of any script: a character of
the Unicode property `Alphabetic`, so `Ⅷ`, `ⓐ` and `一百` have one, and `100` has none. No text holds an
invisible character, and U+0020 is the only white space, in every `catalog_schema`. The invisible characters
are, by Unicode 17.0:

- those of the general categories Cc, Cf, Zl and Zp (control, format and separators), such as U+200D and
  U+202E;
- the others of the property `Default_Ignorable_Code_Point`, such as U+FE0F and U+3164;
- the marks whose `Indic_Syllabic_Category` is `Invisible_Stacker` or `Number_Joiner`, such as U+1039 and
  U+17D2;
- U+2800, U+2D7F, U+FFFC, U+13440 to U+13442, U+16FE4, U+1BC9D and U+1D159.

So a text cannot hold an emoji that needs U+200D or U+FE0F, a word written with U+200C, a no-break space,
or the stacked letters of scripts such as Khmer and Burmese. `{` and `}` appear only in a template, as
part of a placeholder. A breach is `Catalog.Text`. A later version of the app may refuse another
character that shows nothing, in the same schema.

## Patterns

Patterns run with the Rust `regex-lite` crate: time grows linearly with the value, `\d`, `\s`, `\w` and
`\b` are ASCII, and there are no Unicode classes. A pattern always matches the whole value. It is compiled
alone and then anchored, so it cannot escape the anchors. The app and the SDK accept and refuse the same
patterns. A pattern outside these rules is `Catalog.Pattern`:

- It is printable ASCII, within the [limits](#limits).
- A group opens only with `(?:`. So plain and named groups, look-arounds and inline flags are refused. In a
  class or escaped, `(` is a literal.
- Outside a class, an unescaped `{` opens a count, which is exactly `{n}`, `{n,}` or `{n,m}` in ASCII
  digits.
- A count follows only a character (`.` and a literal `}` included), an escape (`\b` included) or a class.
  It never comes first, nor after `^`, `$`, `|`, a parenthesis, `*`, `+`, `?` or another count. Nor does
  `*`, `+` or `?` come after a count or after another of them: `a**`, `a+?` and `a{2}?` are refused.
- The largest numbers of all the counts add up to a [limit](#limits).
- The groups one inside another are within the [limits](#limits).
- Inside a class, `[` is escaped, and `]` never comes first, after `[` or `[^`. So POSIX classes such as
  `[[:alpha:]]` are refused; write `[A-Za-z]`.
- `\xE9`, `\u00E9` and `\U000000E9` name a character outside ASCII, with no braces; an ASCII character is
  written as it is.

`.`, `\S` and `[^a]` match any character, non-ASCII included. A back-reference, or anything else `regex-lite`
cannot compile, is refused too. Example: `[0-9]{4}-[0-9]{2}-[0-9]{2}`.

## Values of inputs

A value given for an input, optional or not, sent or not, has 1 to 1,024 characters and fits its kind. It
is never trimmed. An alias applies only to a value the kind does not accept as given, matched ignoring ASCII
case. An `integer` is sent without leading zeros; any other value as given.

With `max_items`, the value is a comma-separated list. Spaces (U+0020) around each item are ignored. Each
item is checked like a single value, and the items are sent joined by an encoded comma. An empty item, more
than `max_items`, or an item whose text to send repeats another or holds a comma is refused.

The names given must be inputs of the type, in the same case, and every required input must be there. A
value that does not fit is `Input.Value`, which names the input and never holds the value. The order of the
refusals is: unknown names (`Input.Unknown`), then each input in the order of the type (`Input.Missing`,
`Input.Value`).

## Requests

A request is an HTTPS `GET` with no body, so a route must be one that only reads.

The request of an answered type is its route with each path value in its place, with no host and, when
there are query inputs given, `?` and each under its wire name, joined by `&` in the order of the type.
Inputs without `send` do not appear.

With `split`, the value (after its alias) is cut before the first `at` character: the first part goes under
`name` and, right after it, the rest under `rest`. A value without that character is sent whole, with no
`rest`. An empty part is refused.

Every byte outside `A-Z a-z 0-9 - . _ ~` is sent as `%` and two upper-case hexadecimal digits, in the path
and the query alike, so a space is `%20`. In the path, a value equal to `.` or `..` is refused. So no value
adds a segment or a parameter or changes the host.

`copy-status` with `copy` as `QA76.north` gives `/v1/copies?code=QA76&shelf=north`. `branch-loans` with
`branch` as `Main Desk` gives `/v1/branches/central/loans`.

## Answers

A text block gives one line. Its values are copied as the response has them, and a received value is
never read as a template. The blocks are those of the first refusal rule that applies, else those of
`answer`, and the answer says whether it is a refusal. The response may be any JSON value. One that
cannot be read (not JSON, a byte order mark, a lone surrogate, 128 or more levels of nesting, a number
outside a double) or that repeats a name in an object is `Preview.Response`.

An answer refuses unknown and missing inputs as a request does, but checks no value. The SDK preview checks
the values first.

Example: the response `{"state":"on_shelf","loan_days":21,"reservable":false}` gives, for `copy-status`:

```text
State: On the shelf
Loan period: 21 days
Reservable: no
```

### Missing values

A member that is absent, `null` or of a type its format does not read prints the word `not_available`, with
no unit. A path through anything but an object is absent. With `null`, a `null` member prints that word
alone; an absent one still prints `not_available`. With `else`, the member read last decides what prints.

### Numbers

A string prints as it is. An integer from -9223372036854775808 to 18446744073709551615 prints its digits.
Any other number prints, of the shortest plain decimals that read back as the same double, the nearest one
and, of two equally near, the one with an even last digit; never with an exponent or a trailing `.0`. So
`143.0` prints `143`, `1e21` prints `1000000000000000000000` and `-0` prints `-0`. Send a string when a
double lacks the digits.

### Lists and rows

A `list` prints each string as text or, with a `table`, as a name; a number as text when there is no table;
an array as a list; anything else as `not_available`. An empty array prints `none`.

A `rows` block prints `- ` and its template for at most ten items: the first ten, or with `from: "end"` the
last ten in the received order. An empty array gives the line `none`. A member that is not an array gives
`unavailable`, else `not_available`. When rows are left out, the answer holds an entry after them with the
number shown, the number of rows received and the end, and no words, so each app words it.

### Text from the response

A line feed in a received string, alone or after a carriage return, prints as one space, and a tab as it
is. Any other white space but U+0020, and any other [invisible character](#safe-texts), prints as `\u`
and four lower-case hexadecimal digits for each UTF-16 unit: U+202E prints as `\u202e`, and a no-break
space as `\u00a0`. Tables, `before` and `_` work on the string as received. Words, units and table texts
are the pack's and are not escaped. A line may hold received text: show it as plain text, and never read
it as markup or as instructions.

### Pieces of a line

The crate `nolishido-pack` also gives each line as its pieces, in order, whose texts joined are the line; the SDK
preview shows only the line. A piece is one of two:

- **Words** of the pack, the `- ` of a row and the line of an empty or missing list included. They hold nothing of
  the response.
- A **value**: all that a placeholder printed, which may be empty. It counts as received whole, also when a
  table, a unit or a word of the pack printed it, and a `group` is one value.

A value says its [label](#labels) in the language of the answer, if it has one; its path as
[a field](#language-and-fields) is written, the first one when it has an `else`; and its form:

| Form    | When                                                                                                |
| ------- | --------------------------------------------------------------------------------------------------- |
| missing | It prints `not_available` or the word for `null`                                                    |
| number  | A `text` read a number, or a string that is a plain decimal such as `-3` or `0.50`, with any `unit` |
| text    | Anything else, such as `"1e3"`, a flag, a list or a group                                           |

A line also says whether it is one item of a `rows` block.

### Readable response

The crate also gives a whole response as JSON text for people: a member or an item in each line, two spaces for
each level, the members of an object in the order of the bytes of their names, and numbers as
[an answer prints them](#numbers). In names and strings, `"`, `\`, a tab and a line feed are `\"`, `\\`, `\t` and
`\n`, and what an answer escapes, a carriage return included, is `\u` and four digits. So nothing received can pass
for another member, and the text reads back as the same values. A response that an answer refuses is refused with
the same code, and so is a text over its [limit](#limits), which does not affect the answer.

### Language and fields

The answer is in the asked language if the catalog declares it (tags compared ignoring ASCII case, whole),
else in the first declared one, and says which, as the catalog spells it. Choosing `en` for `en-US` is up to
the caller.

The fields of a type are derived: the paths its `answer` values read, each once, in the order of their
placeholders in the first language: the path, then `else`, then the values of a group. In a row they are
written `rows[].member`; when the response is the array of rows, `[].member`; the whole response is `.`; a
row itself is the path of `rows`, or `[]`. Paths used only by `rows`, `if_present` or refusals are no field.
For `branch-events` the fields are `[].title`, `[].date` and `[].rooms`.

## Limits

| Limit                                                                                     | Value                 | Code                    |
| ----------------------------------------------------------------------------------------- | --------------------- | ----------------------- |
| Characters of a text                                                                      | 1 to 1,000            | `Catalog.Text`          |
| Characters of a `label`                                                                   | 1 to 100              | `Catalog.Text`          |
| Characters of a `when_left_out`                                                           | 1 to 200              | `Catalog.Text`          |
| Characters of a `help`                                                                    | 1 to 200              | `Catalog.Text`          |
| Characters of the name of a unit                                                          | 1 to 40               | `Catalog.Text`          |
| Characters of an id or a name                                                             | 64                    | `Catalog.Id`            |
| Characters of a language tag                                                              | 35                    | `Catalog.Language`      |
| Characters of a path                                                                      | 512                   | `Catalog.Shape`         |
| Characters of a member name in a path                                                     | 1 to 64               | `Catalog.Shape`         |
| `min` and `max` of an integer kind                                                        | 0 to 9007199254740991 | `Catalog.Shape`         |
| `max_items`                                                                               | 1 to 1,000            | `Catalog.Shape`         |
| Names in a `by_order`, at least                                                           | 2                     | `Catalog.Shape`         |
| Characters of a route                                                                     | 512                   | `Catalog.Route`         |
| Characters of a pattern                                                                   | 1 to 512              | `Catalog.Pattern`       |
| Sum of the largest numbers of the counts of a pattern                                     | 256                   | `Catalog.Pattern`       |
| Groups one inside another of a pattern                                                    | 32                    | `Catalog.Pattern`       |
| Kinds                                                                                     | 100                   | `Catalog.Limit`         |
| Entries in any other list or map, `languages`, `L`, `[L]` and `values` included           | 1,000                 | `Catalog.Limit`         |
| Characters of the examples, alias names and targets of all `pattern` kinds together       | 65,536                | `Catalog.Limit`         |
| Characters of all the keywords, words of the reading aids and alias names together        | 1,048,576             | `Catalog.Limit`         |
| JSON values of a catalog (every object, list, text, number, boolean and `null`; no names) | 100,000               | `Catalog.Limit`         |
| Characters of a value of an input (each item of a list)                                   | 1 to 1,024            | `Input.Value`           |
| JSON values of a response, counted as those of a catalog                                  | 100,000               | `Preview.Limit`         |
| Values an answer prints: each placeholder each time, a group and each value in it, a list | 10,000                | `Preview.Limit`         |
| Bytes of UTF-8 in the lines of an answer, the `- ` of rows and the pack's words included  | 1,048,576             | `Preview.Limit`         |
| Bytes of UTF-8 in a [readable response](#readable-response)                               | 4,194,304             | `Preview.Limit`         |
| Rows a block shows                                                                        | 10                    | none: they are left out |

In a pack, the 100,000 values are those of `catalog` alone; the rest of the manifest has a
[limit of its own](pack.md#assets-and-safety). The response is counted before anything is built from it, and
printing stops where a limit of the answer is passed. The length of a response in bytes and of all the
values given is up to the program that reads them.

## Rules and codes

| Rule                                                                                                                                                                | Code                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------- |
| Not JSON or not an object; a member unknown, missing, repeated, `null` or of another type; an unknown `is`, `as`, `in`, `from` or `default_mode`                    | `Catalog.Shape`         |
| `catalog_schema` with a fraction or an exponent, `-0`, or out of 64 bits                                                                                            | `Catalog.Shape`         |
| A member where it has no meaning: one of another `is` or `as`, `before` in a `list` without `table`, `from` or `unavailable` without `rows`, a `group` in a `group` | `Catalog.Shape`         |
| A `before`, `at`, `max_items`, `min`, `max` or path out of its shape or range                                                                                       | `Catalog.Shape`         |
| A reading aid in schema 1, or with no word in any language                                                                                                          | `Catalog.Shape`         |
| A `label` in schema 1 or on a value inside a `group`; a `when_left_out` in schema 1 or on a `required` input                                                        | `Catalog.Shape`         |
| A `counts` or a `by_order` in schema 1, or a `by_order` with fewer than two names                                                                                   | `Catalog.Shape`         |
| A `help` or `units` in schema 1 or 2; `units` that is empty or in an input with no `counts`; a unit with no `of` before the last                                    | `Catalog.Shape`         |
| An empty list, one language of `[L]` and the `answer` of a rule included, but the `inputs` of a type, the words of a reading aid and the lists with their own row   | `Catalog.Shape`         |
| `catalog_schema` is another integer                                                                                                                                 | `Catalog.UnknownSchema` |
| `languages` empty, a tag malformed, too long or repeated, or a text without exactly those tags                                                                      | `Catalog.Language`      |
| A text outside [Safe texts](#safe-texts), a brace that is no placeholder, or a keyword, an example question or a word of a reading aid with no letter               | `Catalog.Text`          |
| A `label` or a `when_left_out` over its [limit](#limits), or with no letter                                                                                         | `Catalog.Text`          |
| A `help` over its [limit](#limits) or with no letter; the name of a unit over its own, that does not begin with a letter or that ends with a space                  | `Catalog.Text`          |
| The placeholders of a text differ from `values`                                                                                                                     | `Catalog.Placeholder`   |
| A malformed id, or name of an input, a value or a wire parameter, where it is declared                                                                              | `Catalog.Id`            |
| Repeated: an id in its list, a profile, an input name or a name of `by_order` in a type, a wire name, an alias name in a kind                                       | `Catalog.Id`            |
| A name that nothing declares, malformed ones included, or a fixed word missing                                                                                      | `Catalog.Reference`     |
| A pattern outside [Patterns](#patterns)                                                                                                                             | `Catalog.Pattern`       |
| `min` over `max`, a repeated choice, an example or alias target its kind refuses, or an alias that replaces a valid value, in its own case or in another            | `Catalog.Kind`          |
| A route too long or with a segment not allowed, a repeated placeholder, or placeholders that are not the path inputs                                                | `Catalog.Route`         |
| No `answer` or not one route in an answered type; `inputs`, `answer` or `refusals` in a listed-only one; no `routes`; an empty `answer` of a type                   | `Catalog.Answer`        |
| An input nothing uses, an optional or list path input, a `split` where it is not allowed, or a rule over a list or non-number input                                 | `Catalog.Input`         |
| A `counts` in an input that takes no number or takes a list, or that names one that does not stand before it, takes numbers or a list, or is counted already        | `Catalog.Input`         |
| A `counts` in a `required` input that names one that is not                                                                                                         | `Catalog.Input`         |
| A name of `by_order` out of the order of `inputs`, or of an input that is `only_marked` or has `counts` or `max_items`                                              | `Catalog.Input`         |
| A list, a map, the texts to match, the values, or the keywords, words of the reading aids and alias names together over their [limit](#limits)                      | `Catalog.Limit`         |

## Order of checks

Checking stops at the first fault. Two orders are promised: `catalog_schema` before all else, and the
catalog after the number of values, the shape, the sections and the assets of a manifest. Inside the
catalog, each check covers all of it before the next: version, number of values, the strict reading
(`Shape`), the other shape rules, the other limits, `Language`, `Text`, `Id`, `Reference`, `Placeholder`,
`Answer`, `Route`, `Input` (that of a `by_order` included), `Pattern`, `Kind`, and last the `Input` of each
`counts`, since a kind says whether it takes numbers only once it is judged. The list of `languages` is
judged before any text, and all limits before any pattern is compiled or matched.

## Places

A `Catalog.` refusal carries a place, `at`: either a line and column, only with `Catalog.Shape`, or a JSON
Pointer (RFC 6901) to the member. An empty pointer is the whole catalog. In a pack, line and column are
those of the signed manifest, and a pointer starts at the catalog. A place holds only member names, ids,
alias names, table keys, value names and language tags.

A line and column come from reading the JSON. The column counts bytes, up to:

| Fault                                                         | The column is that of                                                  |
| ------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Unknown member, or one repeated in an object of fixed members | The end of its name                                                    |
| `null`, or a number that is not accepted                      | The end of the value                                                   |
| An array or object where another type is expected             | The character before it                                                |
| A missing member                                              | The closing brace of the object                                        |
| A name repeated in a map                                      | The end of the second value, or the closing brace when nothing follows |

Values are counted before the strict reading, so what the count cannot read (text that is not UTF-8 or
cannot be decoded, too much depth, a number over a double) is placed first, always as `Catalog.Shape`.
A `catalog` that is not an object is `Malformed.Shape` of the manifest, as is a name directly in it that
cannot be decoded; levels of nesting count from the manifest.

The pointer of each code:

| Code            | Points at                                                                                                                                                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Shape`         | The member; a missing one, where it should be (`/kinds/k/pattern`); the inner `as` of a nested group; a reading aid with no word; `/types/0/inputs/1/units`, or `/types/0/inputs/1/units/0` for a unit with no `of` before the last |
| `UnknownSchema` | `/catalog_schema`                                                                                                                                                                                                                   |
| `Language`      | The tag (`/languages/1`, the later one), `/languages` when empty, else the text object (`/types/0/title`)                                                                                                                           |
| `Text`          | The text (`/types/0/title/en`, `/kinds/k/values/1`, `/kinds/k/aliases/<name>`, `/types/0/inputs/1/units/0/name/en`); for a key its holder (`/kinds/k/aliases`, `/tables/t`)                                                         |
| `Placeholder`   | The text of the language that differs (`/types/0/answer/1/text/en`)                                                                                                                                                                 |
| `Id`            | The later member (`/types/1/id`, `/types/0/inputs/1/send/name`, `/types/0/by_order/1`); for a key its holder (`/kinds`)                                                                                                             |
| `Reference`     | The member that names it (`/types/1/topic`, `/types/0/inputs/1/counts`, `/types/0/by_order/1`, `/types/0/inputs/1/units/0/of`); `/words` for a fixed word                                                                           |
| `Pattern`       | `/kinds/k/pattern`                                                                                                                                                                                                                  |
| `Kind`          | `/kinds/k/min`, `/kinds/k/values/2` (the later choice), `/kinds/k/example`, `/kinds/k/aliases/<name>`                                                                                                                               |
| `Route`         | `/types/0/routes/0`                                                                                                                                                                                                                 |
| `Answer`        | `/types/0`                                                                                                                                                                                                                          |
| `Input`         | `/types/0/inputs/1`, `/types/0/refusals/0/over/input` for a rule, `/types/0/inputs/1/counts`, or `/types/0/by_order/1` (the first name that breaks a rule)                                                                          |
| `Limit`         | The list or map over its limit; `/kinds` for the texts to match; empty for the values, and for the keywords, words of the reading aids and alias names together                                                                     |

A pointer never holds a key that is no [safe text](#safe-texts): it ends at the object that holds it, so
an alias whose name has U+200D is placed at `/kinds/k/aliases`.

## Preview and input codes

| Code                  | Meaning                                                         |
| --------------------- | --------------------------------------------------------------- |
| `Preview.UnknownType` | The catalog has no question type with this id                   |
| `Preview.ListedOnly`  | The type only lists its routes; it has no request and no answer |
| `Preview.Response`    | The response cannot be read, or repeats a name in an object     |
| `Preview.Limit`       | The response has too many values, or the text given is too long |
| `Input.Missing`       | A required input was not given; names the input                 |
| `Input.Unknown`       | A name given is not an input of the type; repeats nothing       |
| `Input.Value`         | A value does not fit its input; names the input                 |

An answer is refused in this order: `Preview.UnknownType`, `Preview.ListedOnly`, `Input.Unknown`,
`Input.Missing`, `Preview.Limit` for the response, `Preview.Response`, `Preview.Limit` for the answer. A
request is refused by the first two and then as in [Values of inputs](#values-of-inputs). No refusal holds
anything of the response or of a value. The SDK's arguments and `TypeError` are in its
[README](../../packages/core/pack-sdk/README.md#refusals).
