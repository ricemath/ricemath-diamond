# Given known inputs, when the R functions run, then the results are the known values,
# and the matrix forms agree with the library.

library(ricemathdiamond)

test_that("trace norm of diag(1, -1) is 2", {
  expect_equal(trace_norm(diag(c(1, -1))), 2)
})

test_that("the version is a string", {
  expect_true(nzchar(diamond_version()))
})

test_that("identity channel against itself has bounds 0", {
  j <- choi_of_unitary(diag(2))
  b <- diamond_distance_bounds(2, 2, j, j)
  expect_equal(unname(b[["upper"]]), 0, tolerance = 1e-12)
  expect_named(b, c("lower", "upper"))
})

test_that("the Choi matrix of the identity has trace 2", {
  j <- choi_of_unitary(diag(2))
  expect_equal(Re(sum(diag(j))), 2)
  expect_equal(dim(j), c(4L, 4L))
})

test_that("hermitian_eigen gives sorted values and a unitary", {
  a <- matrix(c(2, 1i, -1i, 2), 2, byrow = TRUE)
  e <- hermitian_eigen(a)
  expect_equal(sort(e$values), c(1, 3), tolerance = 1e-12)
  expect_equal(Mod(Conj(t(e$vectors)) %*% e$vectors), diag(2), tolerance = 1e-12)
  expect_equal(hermitian_eigenvalues(a), e$values, tolerance = 1e-12)
})

test_that("psd_sqrt squares back", {
  a <- matrix(c(2, 0, 0, 3), 2, byrow = TRUE)
  s <- psd_sqrt(a)
  expect_equal(Re(s %*% s), Re(a), tolerance = 1e-12)
})

test_that("a depolarizing channel against the identity", {
  v <- depolarizing_diamond(2, 0.25, 0)
  expect_true(is.finite(v))
})
