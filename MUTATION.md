# Mutation record

## At `b15865b`

2026-12-25, cargo-mutants. 4 tests (CI log: 1 integration test and 3 doc tests). 1 mutant (the
derive function): 1 caught, 0 missed, 0 unviable, 0 timeouts (300 s limit). Baseline passed.

## Earlier run

2026-12-24, commit `643e100a4748a4579cfe1f42e1801de5de353c4d`, cargo-mutants.

- 4 tests (`cargo test -- --list`); 1 mutant listed by cargo-mutants (the derive function).
- Baseline passed. 1 caught, 0 missed, 0 unviable, 0 timeout.
- cargo-mutants does not mutate functions named `new`.
