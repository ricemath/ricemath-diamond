! The tests in c_double precision.
module replay_f64
  use ricemath_diamond, &
    bounds_t => rm_diamond_bounds
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: run_replay, run_extras
  integer, parameter :: wp = c_double

  interface
    subroutine reference(out, status) bind(c, name="ref_extras")
      import :: c_double, c_int32_t
      real(c_double), intent(inout) :: out(*)
      integer(c_int32_t), intent(inout) :: status(*)
    end subroutine reference
  end interface

contains

  include 'replay_body.inc'
  include 'extras_body.inc'

end module replay_f64
