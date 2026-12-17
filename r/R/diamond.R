# R functions of the ricemath-diamond package. Each one calls the C library through .Call.
# A matrix goes to the library as a complex vector in row-major order.

# Run one function of the C library. Returns list(values, complex) or stops with a classed error.
rmd_run <- function(name, ints = integer(0), dbls = numeric(0), a = numeric(0), b = numeric(0)) {
  res <- .Call(rmd_call, name, as.integer(ints), as.double(dbls), a, b)
  status <- res[[1]]
  if (status != 0L) {
    kind <- .Call(rmd_kind_name, status)
    field <- res[[2]]
    reason <- res[[3]]
    msg <- paste0(name, ": ", kind, if (nzchar(field)) paste0(" (", field, ")") else "",
                  if (nzchar(reason)) paste0(": ", reason) else "")
    stop(structure(class = c(paste0("ricemath_", kind), "ricemath_diamond_error", "error", "condition"),
                   list(message = msg, call = NULL, status = status, field = field, reason = reason)))
  }
  list(values = res[[4]], complex = res[[5]])
}

cvec <- function(m) {
  if (is.matrix(m)) as.complex(t(m)) else as.complex(m)
}
rvec <- function(v) as.double(v)
cmat <- function(z, rows, cols = rows) matrix(z, nrow = rows, ncol = cols, byrow = TRUE)
dim_of <- function(m) {
  if (is.matrix(m)) nrow(m) else as.integer(round(sqrt(length(m))))
}

#' Version of the C library.
diamond_version <- function() .Call(rmd_version)

pauli_diagonal_diamond <- function(n, c) rmd_run("pauli_diagonal_diamond", n, a = rvec(c))$values
pauli_channel_diamond <- function(n, p, q) rmd_run("pauli_channel_diamond", n, a = rvec(p), b = rvec(q))$values
qubit_ptm_diamond <- function(a, b) rmd_run("qubit_ptm_diamond", a = rvec(a), b = rvec(b))$values
depolarizing_diamond <- function(d, p, q) rmd_run("depolarizing_diamond", d, c(p, q))$values
unitary_diamond_from_phases <- function(phases) rmd_run("unitary_diamond_from_phases", a = rvec(phases))$values
unitary_diamond_qubit <- function(u, v) rmd_run("unitary_diamond_qubit", a = cvec(u), b = cvec(v))$values
unitary_discrimination_from_phases <- function(prior, phases) {
  rmd_run("unitary_discrimination_from_phases", dbls = prior, a = rvec(phases))$values
}
unitary_discrimination_qubit <- function(prior, u, v) {
  rmd_run("unitary_discrimination_qubit", dbls = prior, a = cvec(u), b = cvec(v))$values
}
hermitian_eigenvalues <- function(a) {
  rmd_run("hermitian_eigenvalues", dim_of(a), a = cvec(a))$values
}
hermitian_eigen <- function(a) {
  d <- dim_of(a)
  r <- rmd_run("hermitian_eigen", d, a = cvec(a))
  list(values = r$values, vectors = cmat(r$complex, d))
}
psd_sqrt <- function(a) {
  d <- dim_of(a)
  cmat(rmd_run("psd_sqrt", d, a = cvec(a))$complex, d)
}
trace_norm <- function(a) rmd_run("trace_norm", dim_of(a), a = cvec(a))$values
operator_norm <- function(a) rmd_run("operator_norm", dim_of(a), a = cvec(a))$values
helstrom_success <- function(prior, rho, sigma) {
  rmd_run("helstrom_success", dim_of(rho), prior, a = cvec(rho), b = cvec(sigma))$values
}
choi_from_kraus <- function(d_in, d_out, kraus) {
  flat <- if (is.list(kraus)) unlist(lapply(kraus, cvec)) else cvec(kraus)
  cmat(rmd_run("choi_from_kraus", c(d_in, d_out), a = as.complex(flat))$complex, d_in * d_out)
}
choi_of_unitary <- function(u) {
  d <- dim_of(u)
  cmat(rmd_run("choi_of_unitary", d, a = cvec(u))$complex, d * d)
}
choi_output_trace <- function(d_in, d_out, j) {
  cmat(rmd_run("choi_output_trace", c(d_in, d_out), a = cvec(j))$complex, d_in)
}
bounds_names <- c("lower", "upper")
diamond_bounds <- function(d_in, d_out, j) {
  structure(rmd_run("diamond_bounds", c(d_in, d_out), a = cvec(j))$values, names = bounds_names)
}
diamond_distance_bounds <- function(d_in, d_out, j1, j2) {
  structure(rmd_run("diamond_distance_bounds", c(d_in, d_out), a = cvec(j1), b = cvec(j2))$values,
            names = bounds_names)
}
diamond_lower_at <- function(d_in, d_out, j, sigma) {
  rmd_run("diamond_lower_at", c(d_in, d_out), a = cvec(j), b = cvec(sigma))$values
}
diamond_lower_product <- function(d_in, d_out, j, ket) {
  rmd_run("diamond_lower_product", c(d_in, d_out), a = cvec(j), b = as.complex(ket))$values
}
pauli_twirl <- function(n, j) rmd_run("pauli_twirl", n, a = cvec(j))$values
average_gate_fidelity <- function(d, j) rmd_run("average_gate_fidelity", d, a = cvec(j))$values
schatten_norm <- function(a, p) rmd_run("schatten_norm", dim_of(a), p, a = cvec(a))$values
state_fidelity <- function(rho, sigma) {
  rmd_run("state_fidelity", dim_of(rho), a = cvec(rho), b = cvec(sigma))$values
}
weyl_channel_diamond <- function(d, p, q) rmd_run("weyl_channel_diamond", d, a = rvec(p), b = rvec(q))$values
dephasing_diamond <- function(d, p, q) rmd_run("dephasing_diamond", d, c(p, q))$values
weyl_channel_choi <- function(d, p) cmat(rmd_run("weyl_channel_choi", d, a = rvec(p))$complex, d * d)
pauli_transfer_matrix <- function(n, j) {
  r <- rmd_run("pauli_transfer_matrix", n, a = cvec(j))$values
  cmat(r, 4^n)
}
process_fidelity <- function(d, j) rmd_run("process_fidelity", d, a = cvec(j))$values
unitarity <- function(n, j) rmd_run("unitarity", n, a = cvec(j))$values
unitary_diamond_copies_from_phases <- function(phases, copies) {
  rmd_run("unitary_diamond_copies_from_phases", c(0L, copies), a = rvec(phases))$values
}
unitary_discrimination_copies_from_phases <- function(prior, phases, copies) {
  rmd_run("unitary_discrimination_copies_from_phases", c(0L, copies), prior, a = rvec(phases))$values
}
copies_for_perfect_discrimination <- function(phases) {
  as.integer(rmd_run("copies_for_perfect_discrimination", a = rvec(phases))$values)
}
pauli_channel_discrimination <- function(prior, n, p, q) {
  rmd_run("pauli_channel_discrimination", n, prior, a = rvec(p), b = rvec(q))$values
}
depolarizing_discrimination <- function(prior, d, p, q) {
  rmd_run("depolarizing_discrimination", d, c(prior, p, q))$values
}
qubit_ptm_discrimination <- function(prior, a, b) {
  rmd_run("qubit_ptm_discrimination", dbls = prior, a = rvec(a), b = rvec(b))$values
}
