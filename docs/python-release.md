# Release the Python package pyrmathdiamond to PyPI

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI
when a `py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its tag
is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher to the project `pyrmathdiamond` with these fields:

- PyPI project: `pyrmathdiamond`
- Owner: `ricemath`
- Repository: `ricemath-diamond`
- Workflow: `wheels.yml`
- Environment: `pypi`

The publisher must exist before the first tag is pushed.

## Release steps

1. Bump `version` in `python/pyproject.toml` (for example `0.1.1`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`).
4. The `wheels` jobs build the wheels. The `publish` job checks that the version equals the tag
   and that every file in `dist` starts with `pyrmathdiamond-`, then uploads them to PyPI.

The Rust tag `v*` does not start this workflow.
