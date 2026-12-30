! The calls of c_reference.c, made from Fortran. wp is the precision.
subroutine run_extras(failures)
  integer, intent(inout) :: failures
  complex(wp) :: rho(4), sigma(4), j(16), vectors(4), choi(16)
  real(wp) :: p(4), q(4), a(3), b(3), phases(2), x, values(2), ptm(16)
  integer(c_int32_t) :: copies, status(16)
  real(c_double) :: want(128), got(128)
  integer(c_int32_t) :: want_status(16)
  integer :: n, s, i
  integer(c_size_t), parameter :: one = 1, two = 2, three = 3, four = 4, c16 = 16

  rho = [cx(0.75, 0.0), cx(0.0, 0.25), cx(0.0, -0.25), cx(0.25, 0.0)]
  sigma = [cx(0.5, 0.0), cx(0.0, 0.0), cx(0.0, 0.0), cx(0.5, 0.0)]
  j = cx(0.0, 0.0)
  j(1) = cx(0.75, 0.0)
  j(4) = cx(0.5, 0.125)
  j(6) = cx(0.25, 0.0)
  j(11) = cx(0.125, 0.0)
  j(13) = cx(0.5, -0.125)
  j(16) = cx(0.875, 0.0)
  p = real([0.625, 0.125, 0.1875, 0.0625], wp)
  q = 0.25_wp
  a = real([0.9, 0.8, 0.7], wp)
  b = real([0.5, 0.4, 0.3], wp)
  phases = real([0.1, 1.3], wp)
  vectors = cx(0.0, 0.0)
  choi = cx(0.0, 0.0)
  ptm = 0
  values = 0
  copies = 0
  n = 0
  s = 0

  x = -1
  call one_value(rm_diamond_schatten_norm(two, rho, four, 3.0_wp, x))
  x = -1
  call one_value(rm_diamond_state_fidelity(two, rho, four, sigma, four, x))
  x = -1
  call one_value(rm_diamond_weyl_channel_diamond(two, p, four, q, four, x))
  x = -1
  call one_value(rm_diamond_dephasing_diamond(three, 0.25_wp, 0.5_wp, x))
  call code(rm_diamond_weyl_channel_choi(two, p, four, choi, c16))
  call complex_values(choi)
  call code(rm_diamond_pauli_transfer_matrix(one, j, c16, ptm, c16))
  do i = 1, 16
    call push(real(ptm(i), c_double))
  end do
  x = -1
  call one_value(rm_diamond_process_fidelity(two, j, c16, x))
  x = -1
  call one_value(rm_diamond_unitarity(one, j, c16, x))
  x = -1
  call one_value(rm_diamond_unitary_diamond_copies_from_phases(phases, two, 2_c_int32_t, x))
  x = -1
  call one_value(rm_diamond_unitary_discrimination_copies_from_phases(0.25_wp, phases, two, &
                                                                     2_c_int32_t, x))
  call code(rm_diamond_copies_for_perfect_discrimination(phases, two, copies))
  call push(real(copies, c_double))
  x = -1
  call one_value(rm_diamond_pauli_channel_discrimination(0.25_wp, one, p, four, q, four, x))
  x = -1
  call one_value(rm_diamond_depolarizing_discrimination(0.25_wp, three, 0.25_wp, 0.5_wp, x))
  x = -1
  call one_value(rm_diamond_qubit_ptm_discrimination(0.25_wp, a, three, b, three, x))
  call code(rm_diamond_hermitian_eigen(two, rho, four, values, two, vectors, four))
  call push(real(values(1), c_double))
  call push(real(values(2), c_double))
  call complex_values(vectors)

  call reference(want, want_status)
  do i = 1, s
    if (status(i) /= want_status(i) .or. status(i) /= 0) then
      print *, 'extras: status of call', i, status(i), want_status(i)
      failures = failures + 1
    end if
  end do
  do i = 1, n
    if (abs(got(i) - want(i)) > 4 * real(epsilon(1.0_wp), c_double)) then
      print *, 'extras: value', i, got(i), want(i)
      failures = failures + 1
    end if
  end do

contains

  complex(wp) function cx(re, im)
    real, intent(in) :: re, im
    cx = cmplx(re, im, wp)
  end function cx

  subroutine code(c)
    integer(c_int32_t), intent(in) :: c
    s = s + 1
    status(s) = c
  end subroutine code

  subroutine push(v)
    real(c_double), intent(in) :: v
    n = n + 1
    got(n) = v
  end subroutine push

  subroutine one_value(c)
    integer(c_int32_t), intent(in) :: c
    call code(c)
    call push(real(x, c_double))
  end subroutine one_value

  subroutine complex_values(z)
    complex(wp), intent(in) :: z(:)
    integer :: m
    do m = 1, size(z)
      call push(real(z(m)%re, c_double))
      call push(real(z(m)%im, c_double))
    end do
  end subroutine complex_values
end subroutine run_extras
