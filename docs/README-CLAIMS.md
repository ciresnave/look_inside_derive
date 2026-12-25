# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 6; 4 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 5; tested 5; untested 0.

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test | Failed | Break |
| --- | --- | --- |
| `the_build_fails_and_prints_the_tree_of_each_type` | yes | not pretty-printed |

Not covered by those counts:

- That the `look_inside` crate re-exports this derive: nothing in this repository tests it.
- That `cargo build` fails: the test runs `cargo check` only.
- The `look_inside_derive = "0.2"` snippet: nothing compares it with `Cargo.toml`.
- The three README examples are `compile_fail` doc tests, which pass on any compile error, and no
  deliberate break is recorded for them.
