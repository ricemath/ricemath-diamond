Feature: pyo3 error classes
  # Proved by python/tests/test_bdd_pyo3_errors.py (plain pytest; this project has no pytest-bdd).

  Scenario: error classes match the ctypes layer
    Given python/pyrmathdiamond/_errors.py
    When each of its exception classes is compared with the pyo3 module
    Then the class exists with the same name, base classes, fields and status number

  Scenario: each status maps to the same class
    Given each C status that the ctypes layer maps to an exception
    When the pyo3 module raises the Rust error for that status
    Then the raised class is the class the ctypes layer raises, including the message
