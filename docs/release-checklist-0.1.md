# Release checklist: ricemath-diamond 0.1.0

The owner publishes. Nothing has been published, tagged or pushed for the release.

**Open before publishing:** `cargo package --list` has not been run (see "Commands run in this row").
Step 2 is its first run, so do not skip it.

## Owner steps

Run each command in the repository root, in this order. The "expected" texts of steps 1 to 6 and 8 were
not produced by a run; they say what to look for.

### 1. Licence check

```sh
cargo deny check licenses
cargo tree --offline -e normal
```

Expected: `licenses ok` (needs `cargo-deny`; the policy is `deny.toml`). The tree shows only
`ricemath-diamond v0.1.0` and `libm`. Also read `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` and
`PROVENANCE.md`.

### 2. Review the package list

```sh
cargo package --list --offline
```

Expected: the list holds `Cargo.toml`, `Cargo.lock`, `README.md`, `CHANGELOG.md`, `CITATION.cff`, both
licence files, `NOTICE`, every file of `src/`, `examples/validation_report.rs`,
`docs/validation-report.json`, `tests/common/mod.rs`, `tests/fixtures/MANIFEST`,
`tests/fixtures/values.tsv`, `tests/fixtures/values_f32.tsv` and the test files of `tests/`.

Decide whether the repository files that a user does not need should ship (`AGENTS.md`, `CLAUDE.md`,
`PLAN.md`, `tools/`, `.cargo/config.toml`). Check that no file of `docs/worker-notes/` is listed. To
leave files out, add `exclude` to `[package]` in `Cargo.toml` and repeat this step.

### 3. Run the gate

```sh
nice -n 10 tools/gate.sh
```

Expected: exit code 0 and the last line `GATE GREEN`.

### 4. Remove `publish = false`

Delete the line `publish = false` and its comment in `Cargo.toml`, then commit.

```sh
grep -c '^publish = false' Cargo.toml
git commit -am "Release 0.1.0: allow publishing"
```

Expected: `grep` prints `0`; the commit changes `Cargo.toml` only.

### 5. Publish dry run

```sh
cargo publish --dry-run
```

Expected: the package is built and verified, and a warning says the upload is aborted because of the dry
run. It needs the network.

### 6. Tag

```sh
git tag -a v0.1.0 -m "ricemath-diamond 0.1.0"
git tag -l v0.1.0
```

Expected: the second command prints `v0.1.0`.

### 7. Push

```sh
git push origin HEAD v0.1.0
```

Expected: the branch and `[new tag] v0.1.0 -> v0.1.0`. Check first that the remote and the `repository`
URL of `Cargo.toml` are the intended ones.

### 8. Publish

```sh
cargo publish
```

Expected: `Published ricemath-diamond v0.1.0`. A published version cannot be replaced.

## Decisions open for the owner

From `PLAN.md`, "Adjustments to the plan row QUANTUM-5":

1. 0.1 has no SDP solver and no general diamond norm; it gives the exact cases and two-sided bounds.
2. Of the "other SDP-based measures", 0.1 has only those with a closed form. The fidelity of channels,
   the completely bounded spectral norm and the max-relative entropy are later.
3. The distance of two unitary channels of dimension above 2 takes the eigenphases from the caller; a
   unitary eigen solver is a later row.
4. Route X is numpy in float64; no comparison with toqito, Qiskit or an independent SDP value was made.

From the "Later, not in 0.1" list of `PLAN.md`:

- an SDP solver and the general diamond norm (the Watrous programs; a separate `alloc` feature or a
  separate crate);
- the fidelity of channels and other SDP measures;
- an eigen solver for unitary matrices;
- the Python package (its own repository), calculator pages, a C ABI and other languages, the platform
  matrix.

## Commands run in this row

### `cargo package --list --allow-dirty --offline`

**Not run.** The authoring session refused the command ("This command requires approval") and it was not
retried in another form. There is no output to record.

What was checked instead, by reading files (this is not the output of cargo):

- `Cargo.toml` has no `include` or `exclude` key.
- A search of the Rust files shows one place that reads a file at run time: `tests/common/mod.rs`, which
  reads `tests/fixtures/values.tsv` and `values_f32.tsv`. The example includes that module by `#[path]`.
- Those three files, `docs/validation-report.json` and `examples/validation_report.rs` are tracked by git,
  and `.gitignore` does not match them.

So no needed file is expected to be missing, but step 2 has to confirm it.

### `tools/gate.sh`

Run on 2026-12-01 with `nice -n 10 tools/gate.sh`, at version 0.1.0. Last lines:

```text
== no_std build for a microcontroller target (thumbv7em-none-eabihf)
   Compiling libm v0.2.16
   Compiling ricemath-diamond v0.1.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.89s

GATE GREEN
```

(The local path after the crate name is left out.) The step "C lint v1" printed `SKIPPED: no C files`.

## crates.io package

The `include` key of `Cargo.toml` limits the package to the Rust crate, its tests and its release
files. The gate step `crates.io package: file list and size` fails when a path outside this list is
packed, when a required file is missing, or when the archive is larger than 5000000 bytes. Output line
on 2026-12-07:

```text
crates.io package: 100 files, archive 578231 bytes
```

Extra paths of `include` (tuple `EXTRA` in the gate step), with the test that reads each:

- `docs/guide/*.md`: `tests/doc_examples.rs` (`include_str!`, `readme_and_guide_links_resolve_inside_repository`, `guide_index_covers_readme_tasks_and_questions`).
- `docs/sverif/report.md`: `tests/sverif.rs` (`include_str!`).
- `spec/*.yaml`: `tests/fn_docs.rs` (`spec_files`); README links also resolve into `spec/`.
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs` (runs the checker with `python3`).
- `PLAN.md`, `docs/c-api.md`, `docs/excel.md`, `docs/go.md`, `docs/matlab.md`, `docs/python.md`,
  `docs/validation-report.json`, `docs/wasm.md`: `tests/doc_examples.rs`
  (`readme_and_guide_links_resolve_inside_repository`: each link target of README and the guides must exist).

### Trusted publishing (owner, after the first publish by hand)

1. crates.io: open the crate `ricemath-diamond`, then Settings, then Trusted Publishing. Add a GitHub
   publisher: repository `ricemath/ricemath-diamond-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: in the repository settings, add the environment `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, merge, and push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` runs a light check (`cargo test --workspace --locked --release`, the tag
   check and `cargo package --locked`). The job `publish-crate` publishes only when the version is not on
   crates.io yet. It gets a short-lived token through trusted publishing; no stored token is used.

### Proof: packed files build and test outside the repository

`cargo package --allow-dirty --offline` passed; last line (local path left out):

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
```

The folder `package/ricemath-diamond-0.1.0/` of the cargo target folder was copied to a new temporary
folder outside the repository, and `cargo test --offline` passed there (exit 0); last line:

```text
all doctests ran in 0.85s; merged doctests compilation took 0.79s
```

A first run failed in `readme_and_guide_links_resolve_inside_repository` because the link targets
`PLAN.md` and `docs/*.md` were not packed; they were added to `include`.
