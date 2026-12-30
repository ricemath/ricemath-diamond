program demo
  use, intrinsic :: iso_c_binding
  use ricemath_diamond
  implicit none
  real(c_double) :: p(4), q(4), distance
  integer(c_int32_t) :: status
  type(rm_diamond_error_detail) :: detail

  ! Chances of the Pauli operations I, X, Y, Z of two noise models of one qubit.
  p = [0.7_c_double, 0.1_c_double, 0.1_c_double, 0.1_c_double]
  q = [0.9_c_double, 0.1_c_double, 0.0_c_double, 0.0_c_double]

  status = rm_diamond_pauli_channel_diamond(1_c_size_t, p, size(p, kind=c_size_t), &
                                            q, size(q, kind=c_size_t), distance, detail)
  if (status /= RM_DIAMOND_OK) error stop 'unexpected error'
  print '(a, f8.6)', 'distance: ', distance

  ! A dimension above 16 is rejected. The program goes on.
  status = rm_diamond_depolarizing_diamond(17_c_size_t, 0.2_c_double, 0.5_c_double, &
                                           distance, detail)
  print '(a, a)', 'kind:     ', rm_diamond_kind_text(status)
  print '(a, a)', 'argument: ', rm_diamond_text(detail%field)
  print '(a, a)', 'reason:   ', rm_diamond_text(detail%reason)
end program demo
