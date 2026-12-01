# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Complex`, `Error` with the input checks, the
  type `DiamondBounds` and the constant `MAX_DIM`.
- `eigen`: the Hermitian eigenvalues and eigenvectors (cyclic complex Jacobi method) and the square root
  of a positive semidefinite matrix; `unitary`: the exact diamond-norm distance of two unitary channels
  from the eigenphases of `U^dagger V` and from two qubit unitaries. Unit tests and the replay of every
  fixture row (f64 and f32).
- Stub modules and specs for the other 18 functions; fixtures for all 23 functions with an mpmath
  oracle, an independent mpmath route and numpy values; fixture, spec and lint checks in the gate.
