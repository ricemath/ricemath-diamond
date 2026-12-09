Feature: the maturin wheel holds and uses the pyo3 module
  Plain pytest tests in python/tests/test_bdd_pyo3_wheel.py prove these scenarios (no pytest-bdd).

  Scenario: installed wheel uses pyo3
    Given the wheel built from the head and installed in a fresh virtual environment
    When import pyrmathdiamond runs
    Then pyrmathdiamond._native_pyo3 is the compiled module in use

  Scenario: replay through pyo3 has equal bits
    Given the installed wheel
    When the fixture replay of python/tests/test_replay.py runs through the pyo3 module
    Then every line passes with equal bits (f64 and f32)

  Scenario: gate is green with wheel step
    Given the head
    When tools/gate.sh runs
    Then its wheel step is not SKIPPED and its last line is GATE GREEN

  Scenario: wheel holds pyo3 module and ctypes layer
    Given the built wheel
    When its file list is read
    Then it holds the compiled pyrmathdiamond/_native_pyo3 abi3 module and the ctypes layer files

  Scenario: workflow builds without publish or secret
    Given .github/workflows/wheels.yml
    When it is parsed
    Then it builds with maturin-action for the same platforms as before and has no publish step and no secret reference

  Scenario: docs describe the compiled module
    Given docs/python.md
    When it is read
    Then it states that the wheel uses the compiled pyo3 module and contains a ctypes vs pyo3 call-overhead note
