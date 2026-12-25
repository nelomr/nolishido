---
default: minor
---

# Ship the type declarations of the UI package

`@nolishido/ui` ships type declarations, so an editor and `vue-tsc` know the props, events, slots and exposed
methods of each component, with what each prop is for. The type check of an app can now report a wrong value
of a prop, a missing required prop or a method that is not exposed, which it let pass before. The sources
still ship and are still what an app imports.

The declarations need `moduleResolution: "bundler"`; with `nodenext` they do not resolve.
