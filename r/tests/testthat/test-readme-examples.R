# Given the R page r/README.md, when its r code blocks run in order in one new environment,
# then each block runs without an error and prints the text of the output block that follows it.
# Installation commands (sh blocks) and the calls shown only in the "Call:" lines are not run.

readme_path <- function() {
  for (up in c("../..", "../../..", "..")) {
    p <- file.path(up, "README.md")
    if (file.exists(p) && any(grepl("^# ricemathdiamond, for R", readLines(p, warn = FALSE)))) return(p)
  }
  stop("the R page r/README.md is missing")
}

# Returns a list of blocks: code (the r block) and expected (the lines of the text block after it, or NULL).
read_example_blocks <- function(path) {
  lines <- readLines(path, warn = FALSE)
  blocks <- list()
  i <- 1
  while (i <= length(lines)) {
    if (identical(lines[i], "```r")) {
      j <- i + 1
      while (j <= length(lines) && !identical(lines[j], "```")) j <- j + 1
      code <- lines[(i + 1):(j - 1)]
      expected <- NULL
      k <- j + 1
      while (k <= length(lines) && !nzchar(lines[k])) k <- k + 1
      if (k <= length(lines) && identical(lines[k], "```text")) {
        m <- k + 1
        while (m <= length(lines) && !identical(lines[m], "```")) m <- m + 1
        expected <- lines[(k + 1):(m - 1)]
        j <- m
      }
      blocks[[length(blocks) + 1]] <- list(code = code, expected = expected)
      i <- j + 1
    } else {
      i <- i + 1
    }
  }
  blocks
}

test_that("the examples of r/README.md run in order and print the output shown on the page", {
  blocks <- read_example_blocks(readme_path())
  expect_gt(length(blocks), 0)

  env <- new.env()
  for (n in seq_along(blocks)) {
    b <- blocks[[n]]
    out <- tryCatch(
      utils::capture.output(eval(parse(text = b$code), envir = env)),
      error = function(e) {
        stop(sprintf("example %d of r/README.md stops: %s", n, conditionMessage(e)), call. = FALSE)
      }
    )
    if (!is.null(b$expected)) {
      expect_equal(trimws(out), trimws(b$expected), info = sprintf("output of example %d", n))
    }
  }
})
