Feature: pyo3 parity with the ctypes layer
  Plain pytest proves each scenario in python/tests/test_bdd_pyo3_parity.py.

  Scenario: public names match
    Then each public name exists in both layers with the same signature and error classes
    # Against the installed wheel: test_public_names_match_in_installed_wheel in
    # python/tests/test_bdd_pyo3_wheel.py, run by the wheel step of tools/gate.sh.

  Scenario: f64 and f32 results match
    Then the same inputs give results equal in bits, or the same error class

  Scenario: buffer inputs and bad buffers
    Then buffers are read through the buffer protocol and bad buffers raise the ctypes error class

  Scenario: defaults match
    Then an omitted parameter gives the same default or the same error as the ctypes layer

  Scenario: stubs match signatures
    Then each public name has a stub with the same parameters and defaults

  Scenario: GIL released for pure math
    Then two threads that call a pure-math function both finish with correct results
