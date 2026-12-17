! The tests in c_double precision.
module replay_f64
  use ricemath_diamond, only: &
    rm_diamond_error_detail, &
    rm_diamond_error_kind, &
    rm_diamond_text, &
    RM_DIAMOND_NO_VALUE, &
    RM_DIAMOND_INVALID_INPUT, &
    bounds_t => rm_diamond_bounds, &
    rm_diamond_average_gate_fidelity, &
    rm_diamond_choi_from_kraus, &
    rm_diamond_choi_of_unitary, &
    rm_diamond_choi_output_trace, &
    rm_diamond_copies_for_perfect_discrimination, &
    rm_diamond_dephasing_diamond, &
    rm_diamond_depolarizing_diamond, &
    rm_diamond_depolarizing_discrimination, &
    rm_diamond_diamond_bounds, &
    rm_diamond_diamond_distance_bounds, &
    rm_diamond_diamond_lower_at, &
    rm_diamond_diamond_lower_product, &
    rm_diamond_helstrom_success, &
    rm_diamond_hermitian_eigen, &
    rm_diamond_hermitian_eigenvalues, &
    rm_diamond_operator_norm, &
    rm_diamond_pauli_channel_diamond, &
    rm_diamond_pauli_channel_discrimination, &
    rm_diamond_pauli_diagonal_diamond, &
    rm_diamond_pauli_transfer_matrix, &
    rm_diamond_pauli_twirl, &
    rm_diamond_process_fidelity, &
    rm_diamond_psd_sqrt, &
    rm_diamond_qubit_ptm_diamond, &
    rm_diamond_qubit_ptm_discrimination, &
    rm_diamond_schatten_norm, &
    rm_diamond_state_fidelity, &
    rm_diamond_trace_norm, &
    rm_diamond_unitarity, &
    rm_diamond_unitary_diamond_copies_from_phases, &
    rm_diamond_unitary_diamond_from_phases, &
    rm_diamond_unitary_diamond_qubit, &
    rm_diamond_unitary_discrimination_copies_from_phases, &
    rm_diamond_unitary_discrimination_from_phases, &
    rm_diamond_unitary_discrimination_qubit, &
    rm_diamond_weyl_channel_choi, &
    rm_diamond_weyl_channel_diamond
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
