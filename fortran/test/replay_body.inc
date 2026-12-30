! Replays every row of one fixture file. wp is the precision of the calls.
subroutine run_replay(path, failures)
  character(len=*), intent(in) :: path
  integer, intent(inout) :: failures
  character(len=200000), save :: line
  integer :: unit, ios, rows, first(10), last(10), f, i, m

  rows = 0
  open (newunit=unit, file=path, status='old', action='read')
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:9) == 'function' // achar(9)) cycle
    m = len_trim(line)
    f = 1
    first(1) = 1
    do i = 1, m
      if (line(i:i) == achar(9) .and. f < 10) then
        last(f) = i - 1
        f = f + 1
        first(f) = i + 1
      end if
    end do
    last(f) = m
    rows = rows + 1
    call row(line(first(1):last(1)), line(first(4):last(4)), line(first(5):last(5)), &
             line(first(6):last(6)), line(first(7):last(7)), line(first(8):last(8)), &
             line(first(9):last(9)))
  end do
  close (unit)
  print '(a, i0, a)', path // ': ', rows, ' rows'
  if (rows /= 317) failures = failures + 1

contains

  subroutine numbers(field, v)
    character(len=*), intent(in) :: field
    real(c_double), allocatable, intent(out) :: v(:)
    character(len=len(field)) :: text
    integer :: n, c
    if (field == '-') then
      allocate (v(0))
      return
    end if
    text = field
    n = 1
    do c = 1, len(text)
      if (text(c:c) == ';') then
        text(c:c) = ' '
        n = n + 1
      end if
    end do
    allocate (v(n))
    read (text, *) v
  end subroutine numbers

  ! Real pairs (re, im) from position lo to hi as complex numbers.
  function cm(a, lo, hi) result(z)
    real(wp), intent(in) :: a(:)
    integer, intent(in) :: lo, hi
    complex(wp), allocatable :: z(:)
    integer :: c, n
    n = max(0, min(hi, size(a)) - lo + 1) / 2
    allocate (z(n))
    do c = 1, n
      z(c) = cmplx(a(lo + 2 * c - 2), a(lo + 2 * c - 1), wp)
    end do
  end function cm

  function reals(z) result(y)
    complex(wp), intent(in) :: z(:)
    real(wp) :: y(2 * size(z))
    y(1::2) = real(z)
    y(2::2) = aimag(z)
  end function reals

  integer(c_size_t) function count_of(z)
    complex(wp), intent(in) :: z(:)
    count_of = size(z, kind=c_size_t)
  end function count_of

  subroutine row(name, ints, args, want, oracle, scale_text, k_text)
    character(len=*), intent(in) :: name, ints, args, want, oracle, scale_text, k_text
    real(c_double), allocatable :: iv(:), av(:), o(:)
    real(wp), allocatable :: a(:), y(:), rest(:)
    complex(wp), allocatable :: z(:), w(:), out(:), vec(:)
    real(c_double) :: scale, k, bound
    integer(c_int32_t) :: st
    integer(c_size_t) :: d, e, n
    integer :: dim, side, half, c
    type(rm_diamond_error_detail) :: detail
    type(bounds_t) :: bnd
    real(wp) :: x

    call numbers(ints, iv)
    call numbers(args, av)
    call numbers(oracle, o)
    scale = 0
    k = 0
    if (scale_text /= '-') read (scale_text, *) scale
    if (k_text /= '-') read (k_text, *) k
    a = real(av, wp)
    n = size(a, kind=c_size_t)
    d = 0
    e = 0
    if (size(iv) > 0) d = nint(iv(1), c_size_t)
    if (size(iv) > 1) e = nint(iv(2), c_size_t)
    dim = int(min(d, 16_c_size_t))
    side = int(min(d * max(e, 1_c_size_t), 16_c_size_t))
    z = cm(a, 1, size(a))
    detail%code = 0
    detail%field = c_null_char
    x = 0

    select case (name)
    case ('hermitian_eigenvalues', 'hermitian_eigen')
      allocate (y(dim), vec(dim * dim))
      y = 0
      if (name == 'hermitian_eigen') then
        st = rm_diamond_hermitian_eigen(d, z, count_of(z), y, int(dim, c_size_t), &
                                        vec, size(vec, kind=c_size_t), detail)
      else
        st = rm_diamond_hermitian_eigenvalues(d, z, count_of(z), y, int(dim, c_size_t), detail)
      end if
    case ('psd_sqrt', 'choi_of_unitary', 'choi_from_kraus', 'choi_output_trace')
      select case (name)
      case ('psd_sqrt')
        allocate (out(dim * dim))
        st = rm_diamond_psd_sqrt(d, z, count_of(z), out, count_of(out), detail)
      case ('choi_of_unitary')
        allocate (out(dim**4))
        st = rm_diamond_choi_of_unitary(d, z, count_of(z), out, count_of(out), detail)
      case ('choi_from_kraus')
        allocate (out(side * side))
        st = rm_diamond_choi_from_kraus(d, e, z, count_of(z), out, count_of(out), detail)
      case default
        allocate (out(dim * dim))
        st = rm_diamond_choi_output_trace(d, e, z, count_of(z), out, count_of(out), detail)
      end select
      y = reals(out)
    case ('trace_norm')
      st = rm_diamond_trace_norm(d, z, count_of(z), x, detail)
      y = [x]
    case ('operator_norm')
      st = rm_diamond_operator_norm(d, z, count_of(z), x, detail)
      y = [x]
    case ('average_gate_fidelity')
      st = rm_diamond_average_gate_fidelity(d, z, count_of(z), x, detail)
      y = [x]
    case ('helstrom_success')
      z = cm(a, 2, 1 + 2 * dim * dim)
      w = cm(a, 2 + 2 * dim * dim, size(a))
      st = rm_diamond_helstrom_success(d, a(1), z, count_of(z), w, count_of(w), x, detail)
      y = [x]
    case ('diamond_bounds', 'diamond_distance_bounds')
      if (name == 'diamond_bounds') then
        st = rm_diamond_diamond_bounds(d, e, z, count_of(z), bnd, detail)
      else
        half = 2 * int(d * d * e * e)
        z = cm(a, 1, half)
        w = cm(a, half + 1, size(a))
        st = rm_diamond_diamond_distance_bounds(d, e, z, count_of(z), w, count_of(w), bnd, detail)
      end if
      y = [real(wp) :: 0, 0]
      if (st == 0) y = [bnd%lower, bnd%upper]
    case ('diamond_lower_at', 'diamond_lower_product')
      half = 2 * int(d * e * d * e)
      z = cm(a, 1, half)
      w = cm(a, half + 1, size(a))
      if (name == 'diamond_lower_at') then
        st = rm_diamond_diamond_lower_at(d, e, z, count_of(z), w, count_of(w), x, detail)
      else
        st = rm_diamond_diamond_lower_product(d, e, z, count_of(z), w, count_of(w), x, detail)
      end if
      y = [x]
    case ('unitary_diamond_from_phases')
      st = rm_diamond_unitary_diamond_from_phases(a, n, x, detail)
      y = [x]
    case ('unitary_discrimination_from_phases')
      rest = a(2:)
      st = rm_diamond_unitary_discrimination_from_phases(a(1), rest, n - 1, x, detail)
      y = [x]
    case ('unitary_diamond_qubit')
      z = cm(a, 1, 8)
      w = cm(a, 9, size(a))
      st = rm_diamond_unitary_diamond_qubit(z, count_of(z), w, count_of(w), x, detail)
      y = [x]
    case ('unitary_discrimination_qubit')
      z = cm(a, 2, 9)
      w = cm(a, 10, size(a))
      st = rm_diamond_unitary_discrimination_qubit(a(1), z, count_of(z), w, count_of(w), x, detail)
      y = [x]
    case ('pauli_diagonal_diamond')
      st = rm_diamond_pauli_diagonal_diamond(d, a, n, x, detail)
      y = [x]
    case ('pauli_channel_diamond', 'qubit_ptm_diamond')
      half = int(min(n, 4_c_size_t**min(d, 4_c_size_t)))
      if (name == 'qubit_ptm_diamond') half = min(3, int(n))
      y = a(:half)
      rest = a(half + 1:)
      if (name == 'qubit_ptm_diamond') then
        st = rm_diamond_qubit_ptm_diamond(y, size(y, kind=c_size_t), rest, &
                                          size(rest, kind=c_size_t), x, detail)
      else
        st = rm_diamond_pauli_channel_diamond(d, y, size(y, kind=c_size_t), rest, &
                                              size(rest, kind=c_size_t), x, detail)
      end if
      y = [x]
    case ('depolarizing_diamond')
      st = rm_diamond_depolarizing_diamond(d, a(1), a(2), x, detail)
      y = [x]
    case ('pauli_twirl')
      allocate (y(4**min(int(d), 2)))
      y = 0
      st = rm_diamond_pauli_twirl(d, z, count_of(z), y, size(y, kind=c_size_t), detail)
    case default
      print *, 'unknown function ', name
      failures = failures + 1
      return
    end select

    bound = k * real(epsilon(1.0_wp), c_double) * scale
    if (want == 'NoValue') then
      if (rm_diamond_error_kind(st) /= RM_DIAMOND_NO_VALUE) call bad(name, args, 'no NoValue', st)
    else if (want /= '-') then
      if (rm_diamond_error_kind(st) /= RM_DIAMOND_INVALID_INPUT) then
        call bad(name, args, 'not rejected', st)
      else if ('InvalidInput:' // rm_diamond_text(detail%field) /= want) then
        call bad(name, args, 'wrong field ' // rm_diamond_text(detail%field), st)
      end if
    else if (st /= 0) then
      call bad(name, args, 'unexpected error', st)
    else if (size(y) /= size(o)) then
      call bad(name, args, 'wrong length', st)
    else
      do c = 1, size(o)
        if (.not. abs(real(y(c), c_double) - o(c)) <= bound) then
          call bad(name, args, 'value differs', st)
          exit
        end if
      end do
    end if
  end subroutine row

  subroutine bad(name, args, what, st)
    character(len=*), intent(in) :: name, args, what
    integer(c_int32_t), intent(in) :: st
    print *, name, ': ', what, ' status ', st, ' args ', args(:min(len(args), 80))
    failures = failures + 1
  end subroutine bad
end subroutine run_replay
