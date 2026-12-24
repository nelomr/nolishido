# Semver policy

Versions are 0.y.z. A `y` bump may break the public API of any crate or package; a `z` bump never does,
as described in the
[Cargo SemVer guide](https://doc.rust-lang.org/cargo/reference/semver.html#change-categories). This
holds until the ports settle; 1.0.0 is the maintainer's decision.

## Dependents

Use caret ranges on the minor: `nolishido-shell = "0.5"`, `"@nolishido/ui": "^0.4.0"`.

## `@nolishido/ui`

Breaking: removing or renaming an export, a prop, an event, a slot or a token; a new required prop or a new
required text; another default; a token with another meaning; a newer oldest version of Vue or macOS. Not
breaking: a new component, optional prop, slot or token; the value of a token; the markup and the class names,
which are not public.

## API evolution

- New public enums and structs that the core may extend, and that dependents do not build by literal,
  are `#[non_exhaustive]` when introduced.
- A public trait that only the core implements is sealed when introduced; a trait that apps implement
  is not.
- `ExtensionRefusal` is `#[non_exhaustive]`: the core may add refusal kinds. `ShellExtension` has
  private fields, so dependents cannot build it by literal.
