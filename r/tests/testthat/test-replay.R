# Given every function of the header, when it is called with the cases of the repository fixtures,
# then its result agrees with the fixture value, and a rejected case gives an R error.
# Each function name is listed once in LAYOUT below: its argument pieces in header order.

run <- ricemathdiamond:::rmd_run
eps <- 2^-52

fixture_dir <- function() {
  for (up in c("../../../tests", "../../tests", "../tests")) {
    if (file.exists(file.path(up, "fixtures", "values.tsv"))) return(up)
  }
  NULL
}

read_rows <- function(path) {
  lines <- readLines(path, warn = FALSE)
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  cols <- strsplit(lines[1], "\t", fixed = TRUE)[[1]]
  rows <- lapply(lines[-1], function(l) {
    f <- strsplit(l, "\t", fixed = TRUE)[[1]]
    stats::setNames(as.list(f), cols)
  })
  rows
}

nums <- function(s) if (identical(s, "-")) numeric(0) else as.numeric(strsplit(s, ";", fixed = TRUE)[[1]])

# Piece kinds: s scalar, r real vector, c complex vector. first(i) is the number of reals of the first
# vector when two vectors follow (NULL: half of the rest).
LAYOUT <- list(
  pauli_diagonal_diamond = list("r"),
  pauli_channel_diamond = list("r", "r", first = function(i) 4^min(i[1], 4)),
  qubit_ptm_diamond = list("r", "r", first = function(i) 3),
  depolarizing_diamond = list("s", "s"),
  weyl_channel_diamond = list("r", "r", first = function(i) i[1]^2),
  dephasing_diamond = list("s", "s"),
  weyl_channel_choi = list("r"),
  unitary_diamond_from_phases = list("r"),
  unitary_diamond_qubit = list("c", "c", first = function(i) 8),
  unitary_discrimination_from_phases = list("s", "r"),
  unitary_discrimination_qubit = list("s", "c", "c", first = function(i) 8),
  hermitian_eigenvalues = list("c"),
  hermitian_eigen = list("c"),
  psd_sqrt = list("c"),
  trace_norm = list("c"),
  operator_norm = list("c"),
  helstrom_success = list("s", "c", "c", first = function(i) 2 * i[1]^2),
  state_fidelity = list("c", "c", first = function(i) 2 * i[1]^2),
  schatten_norm = list("s", "c"),
  choi_from_kraus = list("c"),
  choi_of_unitary = list("c"),
  choi_output_trace = list("c"),
  diamond_bounds = list("c"),
  diamond_distance_bounds = list("c", "c", first = function(i) 2 * (i[1] * i[2])^2),
  diamond_lower_at = list("c", "c", first = function(i) 2 * (i[1] * i[2])^2),
  diamond_lower_product = list("c", "c", first = function(i) 2 * (i[1] * i[2])^2),
  pauli_twirl = list("c"),
  average_gate_fidelity = list("c"),
  pauli_transfer_matrix = list("c"),
  process_fidelity = list("c"),
  unitarity = list("c"),
  unitary_diamond_copies_from_phases = list("r"),
  unitary_discrimination_copies_from_phases = list("s", "r"),
  copies_for_perfect_discrimination = list("r"),
  pauli_channel_discrimination = list("s", "r", "r"),
  depolarizing_discrimination = list("s", "s", "s"),
  qubit_ptm_discrimination = list("s", "r", "r", first = function(i) 3)
)
COPIES <- c("unitary_diamond_copies_from_phases", "unitary_discrimination_copies_from_phases")

as_cx <- function(x) {
  if (length(x) %% 2 == 1) x <- x[-length(x)]
  if (length(x) == 0) return(complex(0))
  complex(real = x[seq(1, length(x), by = 2)], imaginary = x[seq(2, length(x), by = 2)])
}

# Turn one fixture row into the arguments of rmd_run.
call_row <- function(fn, ints, args) {
  lay <- LAYOUT[[fn]]
  # The fixture row of schatten_norm lists the matrix pairs and then p; the layout takes p first.
  if (fn == "schatten_norm") args <- c(args[length(args)], args[-length(args)])
  nm <- names(lay)
  if (is.null(nm)) nm <- rep("", length(lay))
  kinds <- unlist(lay[nm != "first"])
  dbls <- numeric(0)
  vecs <- list()
  pos <- 1
  nvec <- sum(kinds != "s")
  for (k in seq_along(kinds)) {
    if (kinds[k] == "s") {
      dbls <- c(dbls, if (pos <= length(args)) args[pos] else 0)
      pos <- pos + 1
    } else {
      rest <- if (pos <= length(args)) args[pos:length(args)] else numeric(0)
      take <- length(rest)
      if (nvec == 2 && length(vecs) == 0) {
        take <- if (is.null(lay$first)) length(rest) %/% 2 else min(lay$first(ints), length(rest))
      }
      if (pos > length(args)) take <- 0
      part <- rest[seq_len(take)]
      vecs[[length(vecs) + 1]] <- if (kinds[k] == "c") as_cx(part) else as.double(part)
      pos <- pos + take
    }
  }
  while (length(vecs) < 2) vecs[[length(vecs) + 1]] <- numeric(0)
  if (fn %in% COPIES) ints <- c(0L, ints[1])
  list(ints = ints, dbls = dbls, a = vecs[[1]], b = vecs[[2]])
}

flatten_result <- function(r) {
  z <- r$complex
  c(r$values, as.vector(rbind(Re(z), Im(z))))
}

replay_file <- function(path) {
  rows <- read_rows(path)
  seen <- character(0)
  for (r in rows) {
    fn <- r[[1]]
    seen <- union(seen, fn)
    # R makes the output room itself, so a row for a short output buffer cannot arise in R.
    if (identical(r$error, "InvalidInput:out")) next
    ints <- as.integer(nums(r$ints))
    c <- call_row(fn, ints, nums(r$args))
    at <- paste(fn, r$case, r$ints)
    res <- tryCatch(run(fn, c$ints, c$dbls, c$a, c$b), error = function(e) e)
    if (r$error != "-") {
      expect_true(inherits(res, "ricemath_diamond_error"), info = paste(at, "must give an error"))
      want <- if (startsWith(r$error, "NoValue")) "ricemath_no_value" else "ricemath_invalid_input"
      expect_true(inherits(res, want), info = paste(at, "error kind", want))
    } else {
      expect_false(inherits(res, "error"), info = paste(at, "gave an error"))
      if (!inherits(res, "error")) {
        y <- flatten_result(res)
        o <- nums(r$o)
        if (fn == "hermitian_eigen") y <- y[seq_along(o)]
        bound <- as.numeric(r$k) * eps * as.numeric(r$scale)
        expect_length(y, length(o))
        if (length(y) == length(o)) {
          if (fn == "hermitian_eigen") {
            n <- c$ints[1]
            expect_lte(max(abs(y[seq_len(n)] - o[seq_len(n)])), bound, label = at)
          } else {
            expect_lte(max(abs(y - o)), bound, label = at)
          }
        }
      }
    }
  }
  seen
}

test_that("every fixture row of every function replays", {
  root <- fixture_dir()
  skip_if(is.null(root), "the repository fixtures are not here")
  seen <- character(0)
  for (f in c("fixtures/values.tsv", "data/copies.tsv", "data/fidelity.tsv", "data/pdiscrim.tsv",
              "data/ptm.tsv", "data/weyl.tsv")) {
    seen <- union(seen, replay_file(file.path(root, f)))
  }
  expect_setequal(seen, names(LAYOUT))
})
