! Run from the folder fortran/: the fixtures are in ../tests/fixtures/.
program check
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_diamond
  use replay_f64, only: replay64 => run_replay, extras64 => run_extras
  use replay_f32, only: replay32 => run_replay, extras32 => run_extras
  implicit none
  integer :: failures

  failures = 0
  call replay64('../tests/fixtures/values.tsv', failures)
  call replay32('../tests/fixtures/values_f32.tsv', failures)
  call extras64(failures)
  call extras32(failures)
  call rejected_input()
  if (failures /= 0) then
    print *, 'failures:', failures
    error stop 1
  end if
  print '(a)', 'all Fortran tests passed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      print *, 'failed: ', what
      failures = failures + 1
    end if
  end subroutine expect

  ! A rejected input gives a status, leaves the output alone and does not stop.
  subroutine rejected_input()
    complex(c_double_complex) :: a(4)
    real(c_double) :: x
    integer(c_int32_t) :: st
    type(rm_diamond_error_detail) :: detail

    a = (1.0_c_double, 0.0_c_double)
    x = -7
    st = rm_diamond_trace_norm(0_c_size_t, a, 4_c_size_t, x, detail)
    call expect(rm_diamond_error_kind(st) == RM_DIAMOND_INVALID_INPUT, 'd = 0')
    call expect(detail%code == st .and. rm_diamond_text(detail%field) == 'd', 'detail field')
    call expect(len(rm_diamond_text(detail%reason)) > 0, 'detail reason')
    call expect(rm_diamond_kind_text(st) == 'invalid_input', 'kind name')
    call expect(x == -7, 'output not written')
    a(1) = cmplx(ieee_value(x, ieee_quiet_nan), 0.0_c_double, c_double_complex)
    st = rm_diamond_trace_norm(2_c_size_t, a, 4_c_size_t, x)
    call expect(st /= RM_DIAMOND_OK .and. x == -7, 'NaN without detail')
    call expect(len(rm_diamond_version_text()) > 0, 'version')
  end subroutine rejected_input
end program check
