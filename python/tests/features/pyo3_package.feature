Feature: pyo3 package
  # Proved by python/tests/test_bdd_pyo3_package.py (plain pytest; this project has no pytest-bdd).

  Scenario: pyo3 package builds clean
    Given the head
    When cargo build and cargo clippy run on python/pyo3/Cargo.toml with the root lint tables
    Then both exit 0 with no warnings

  Scenario: root workspace excludes python/pyo3
    Given the root Cargo.toml
    When cargo metadata runs at the root
    Then python/pyo3 is not a workspace member

  Scenario: compiled module imports
    Given the built pyo3 module
    When import pyrmathdiamond._native_pyo3 runs
    Then the import succeeds and the module name is pyrmathdiamond._native_pyo3

  Scenario: no unsafe and no numpy
    Given the source of python/pyo3
    When it is searched
    Then it contains no unsafe block and no dependency on the numpy crate
