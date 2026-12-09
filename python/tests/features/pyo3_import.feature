Feature: pyo3 import switch
  Plain pytest proves each scenario in python/tests/test_bdd_pyo3_import.py.

  Scenario: import selects pyo3 else ctypes
    Given the pyo3 module is present
    When import pyrmathdiamond runs
    Then the package uses pyrmathdiamond._native_pyo3
    And with the pyo3 module absent the package uses the ctypes layer and every public name exists
