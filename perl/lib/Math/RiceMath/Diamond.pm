package Math::RiceMath::Diamond;
use strict;
use warnings;
our $VERSION = 'v0.1.1';
use Exporter 'import';
use Math::RiceMath::Diamond::FFI;
our @EXPORT_OK;

# D: size, R: real, c/r: complex/real input, C/V: complex/real output, B/S: result.
my @functions = (
    [ 'choi_from_kraus',                           'd_in:D d_out:D kraus:c out:C' ],
    [ 'choi_of_unitary',                           'd:D u:c out:C' ],
    [ 'choi_output_trace',                         'd_in:D d_out:D j:c out:C' ],
    [ 'hermitian_eigenvalues',                     'd:D a:c values:V' ],
    [ 'hermitian_eigen',                           'd:D a:c values:V vectors:C' ],
    [ 'psd_sqrt',                                  'd:D a:c out:C' ],
    [ 'diamond_bounds',                            'd_in:D d_out:D j:c out:B' ],
    [ 'diamond_distance_bounds',                   'd_in:D d_out:D j1:c j2:c out:B' ],
    [ 'trace_norm',                                'd:D a:c out:S' ],
    [ 'operator_norm',                             'd:D a:c out:S' ],
    [ 'helstrom_success',                          'd:D prior:R rho:c sigma:c out:S' ],
    [ 'schatten_norm',                             'd:D a:c p:R out:S' ],
    [ 'state_fidelity',                            'd:D rho:c sigma:c out:S' ],
    [ 'pauli_diagonal_diamond',                    'n:D c:r out:S' ],
    [ 'pauli_channel_diamond',                     'n:D p:r q:r out:S' ],
    [ 'qubit_ptm_diamond',                         'a:r b:r out:S' ],
    [ 'depolarizing_diamond',                      'd:D p:R q:R out:S' ],
    [ 'weyl_channel_diamond',                      'd:D p:r q:r out:S' ],
    [ 'dephasing_diamond',                         'd:D p:R q:R out:S' ],
    [ 'weyl_channel_choi',                         'd:D p:r out:C' ],
    [ 'pauli_twirl',                               'n:D j:c out:V' ],
    [ 'average_gate_fidelity',                     'd:D j:c out:S' ],
    [ 'pauli_transfer_matrix',                     'n:D j:c out:V' ],
    [ 'process_fidelity',                          'd:D j:c out:S' ],
    [ 'unitarity',                                 'n:D j:c out:S' ],
    [ 'unitary_diamond_from_phases',               'phases:r out:S' ],
    [ 'unitary_diamond_qubit',                     'u:c v:c out:S' ],
    [ 'unitary_discrimination_from_phases',        'prior:R phases:r out:S' ],
    [ 'unitary_discrimination_qubit',              'prior:R u:c v:c out:S' ],
    [ 'unitary_diamond_copies_from_phases',        'phases:r copies:U out:S' ],
    [ 'unitary_discrimination_copies_from_phases', 'prior:R phases:r copies:U out:S' ],
    [ 'copies_for_perfect_discrimination',         'phases:r out:N' ],
    [ 'pauli_channel_discrimination',              'prior:R n:D p:r q:r out:S' ],
    [ 'depolarizing_discrimination',               'prior:R d:D p:R q:R out:S' ],
    [ 'qubit_ptm_discrimination',                  'prior:R a:r b:r out:S' ],
    [ 'diamond_lower_at',                          'd_in:D d_out:D j:c sigma:c out:S' ],
    [ 'diamond_lower_product',                     'd_in:D d_out:D j:c ket:c out:S' ],
);
for my $row (@functions) {
    my ( $name, $args ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $public = $name . $suffix;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the fixed public binding table.
        *{$public}
            = Math::RiceMath::Diamond::FFI::make( 'rm_diamond_' . $public, $args, length $suffix );
        push @EXPORT_OK, $public;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Diamond - diamond norm and related functions over the ricemath-diamond C library

=head1 SYNOPSIS

    use Math::RiceMath::Diamond qw(trace_norm);
    my $norm = trace_norm(2, [[1,0],[0,0],[0,0],[-1,0]]);

=head1 DESCRIPTION

All functions below have a C<_f32> twin. Arguments follow Rust order.
Complex entries are C<[re, im]> pairs, and matrices are row-major array references.
Pre-sized output arrays are filled on success and returned (both for C<hermitian_eigen>).
Bounds return C<{lower, upper}>; other results are scalars.
Dimensions are at most 16, with C<d_in * d_out E<lt>= 16> for Choi matrices.

    choi_from_kraus(d_in, d_out, kraus, out) / choi_from_kraus_f32
    choi_of_unitary(d, u, out) / choi_of_unitary_f32
    choi_output_trace(d_in, d_out, j, out) / choi_output_trace_f32
    hermitian_eigenvalues(d, a, values) / hermitian_eigenvalues_f32
    hermitian_eigen(d, a, values, vectors) / hermitian_eigen_f32
    psd_sqrt(d, a, out) / psd_sqrt_f32
    diamond_bounds(d_in, d_out, j) / diamond_bounds_f32
    diamond_distance_bounds(d_in, d_out, j1, j2) / diamond_distance_bounds_f32
    trace_norm(d, a) / trace_norm_f32
    operator_norm(d, a) / operator_norm_f32
    helstrom_success(d, prior, rho, sigma) / helstrom_success_f32
    schatten_norm(d, a, p) / schatten_norm_f32
    state_fidelity(d, rho, sigma) / state_fidelity_f32
    pauli_diagonal_diamond(n, c) / pauli_diagonal_diamond_f32
    pauli_channel_diamond(n, p, q) / pauli_channel_diamond_f32
    qubit_ptm_diamond(a, b) / qubit_ptm_diamond_f32
    depolarizing_diamond(d, p, q) / depolarizing_diamond_f32
    weyl_channel_diamond(d, p, q) / weyl_channel_diamond_f32
    dephasing_diamond(d, p, q) / dephasing_diamond_f32
    weyl_channel_choi(d, p, out) / weyl_channel_choi_f32
    pauli_twirl(n, j, out) / pauli_twirl_f32
    average_gate_fidelity(d, j) / average_gate_fidelity_f32
    pauli_transfer_matrix(n, j, out) / pauli_transfer_matrix_f32
    process_fidelity(d, j) / process_fidelity_f32
    unitarity(n, j) / unitarity_f32
    unitary_diamond_from_phases(phases) / unitary_diamond_from_phases_f32
    unitary_diamond_qubit(u, v) / unitary_diamond_qubit_f32
    unitary_discrimination_from_phases(prior, phases) / unitary_discrimination_from_phases_f32
    unitary_discrimination_qubit(prior, u, v) / unitary_discrimination_qubit_f32
    unitary_diamond_copies_from_phases(phases, copies) / unitary_diamond_copies_from_phases_f32
    unitary_discrimination_copies_from_phases(prior, phases, copies) / unitary_discrimination_copies_from_phases_f32
    copies_for_perfect_discrimination(phases) / copies_for_perfect_discrimination_f32
    pauli_channel_discrimination(prior, n, p, q) / pauli_channel_discrimination_f32
    depolarizing_discrimination(prior, d, p, q) / depolarizing_discrimination_f32
    qubit_ptm_discrimination(prior, a, b) / qubit_ptm_discrimination_f32
    diamond_lower_at(d_in, d_out, j, sigma) / diamond_lower_at_f32
    diamond_lower_product(d_in, d_out, j, ket) / diamond_lower_product_f32

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::Diamond::Error> subclass:
C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic> or C<UnknownError>.
The object retains the C status, kind, kind name, core field, reason and optional
C parameter position. Numeric details are present only when their C bits are set.
Missing libraries throw C<Math::RiceMath::Diamond::Error::LibraryNotFound>,
with both C<RICEMATH_DIAMOND_LIB> and the repository default path in the message.

=head1 LICENSE

MIT OR Apache-2.0

=cut
