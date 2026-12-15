# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from spec/ in this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

The gate runs `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in .golangci.yml in this folder.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-diamond/issues.
