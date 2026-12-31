# Interface

The crate is used in the place of inferno 0.12, so the interface was not ours to design: the paths,
types, fields, defaults and feature names are inferno's, written down in [../spec/](../spec/) from its
published documentation. A dependent renames the dependency and changes nothing else.

Two public types come from other crates, and stay: `flamegraph::color::Color` is `rgb::RGB8`, and
messages go through `log`. Everything else is our own type.

What was left to decide:

- **One program instead of eleven.** `flintstack <command>` is one file to install. It looks at the
  name it was started with, so links with the old names work.
- **No command line library.** The options are few and fixed. A library that only draws graphs, such
  as `pprof`, gets nothing extra from the default features.
- **Errors instead of panics.** Where inferno panics on odd input, there is nothing to be compatible
  with. We return an error, or go on if the result is unambiguous.
- **Reproducible files.** Colours that inferno calls random come from a generator with a fixed start.
  It starts afresh for each graph here, so two equal profiles give two equal files, also in one
  process.
