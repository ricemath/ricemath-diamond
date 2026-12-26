# Release 0.2.0

All package files say 0.2.0. The test `tests/package_versions.rs` fails when two differ.
Do the steps in this order. Stop at the first failure and read "When one registry fails".

## Order, tags and commands

1. Gate: run `tools/gate.sh`. The last line must be `GATE GREEN`.
2. Rust crate: tag `v0.2.0`. Run `cargo publish -p ricemath-diamond` from the root.
3. C library archives: tag `c-v0.2.0`. The release workflow builds the archives.
4. Python: tag `py-v0.2.0`. The release workflow uploads `pyrmathdiamond` 0.2.0 to PyPI.
5. npm: publish `@ricemath/diamond` 0.2.0 from `wasm/js` (`npm publish --access public`).
6. Go: tag `go/v0.2.0` (the module `ricemath.com/diamond`).
7. Other packages (Perl, Java, C#, R, MATLAB and Octave, Excel, Fortran, COBOL): build each from the tag as its page says.
8. After the release, change the sentences that say what a user can install today from 0.1.2 to 0.2.0.

## Check after the release

- crates.io: `cargo search ricemath-diamond` shows 0.2.0; a new project with `cargo add ricemath-diamond@0.2.0` builds.
- PyPI: `pip install pyrmathdiamond==0.2.0` in a clean virtual environment, then run the example of `docs/python.md`.
- npm: `npm view @ricemath/diamond version` prints 0.2.0; run `wasm/js/example.mjs`.
- Go: `go get ricemath.com/diamond@v0.2.0` in a clean module; `diamond.Version` is `0.2.0`.
- C archives: unpack one archive and compile the example of `docs/c-api.md`.

## When one registry fails after another has the version

A published version cannot be replaced. Do not delete a tag that a registry has already used.

1. Find which registries have 0.2.0 with the checks above.
2. Fix the cause (credential, network, build) and run the failed step again with the same tag.
3. If the fix needs a change of code, do not reuse 0.2.0 on the registry that has it: yank it (`cargo yank --version 0.2.0 ricemath-diamond`, `npm deprecate`, PyPI "yank") and release 0.2.1 in every registry.
4. Write the result in `CHANGELOG.md`.
