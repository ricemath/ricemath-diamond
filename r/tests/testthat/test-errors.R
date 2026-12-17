# Given input the C library rejects, when a function is called, then R gets an error
# of class ricemath_diamond_error and the session keeps running.

library(ricemathdiamond)

test_that("a bad dimension gives a classed error", {
  e <- tryCatch(trace_norm(matrix(complex(real = 1:6), 2, 3)), error = function(e) e)
  expect_s3_class(e, "ricemath_diamond_error")
  expect_s3_class(e, "ricemath_invalid_input")
})

test_that("a non-finite value gives an error and the next call works", {
  expect_error(trace_norm(matrix(c(NaN, 0, 0, 1), 2)), class = "ricemath_diamond_error")
  expect_equal(trace_norm(diag(2)), 2)
})

test_that("an empty input gives an error", {
  expect_error(pauli_diagonal_diamond(1, numeric(0)), class = "ricemath_diamond_error")
  expect_error(unitary_diamond_from_phases(numeric(0)), class = "ricemath_diamond_error")
})

test_that("a prior outside 0 to 1 gives an error", {
  expect_error(unitary_discrimination_from_phases(2, c(0, 1)), class = "ricemath_diamond_error")
})

test_that("the error message names the function", {
  e <- tryCatch(depolarizing_diamond(99, 0.1, 0.1), error = function(e) e)
  expect_match(conditionMessage(e), "depolarizing_diamond")
})
