package Math::RiceMath::Diamond;
use strict;
use warnings;
our $VERSION = '0.1.0';
use Exporter 'import';
use Math::RiceMath::Diamond::FFI;
our @EXPORT_OK;

# D: size, R: real, c/r: complex/real input, C/V: complex/real output, B/S: result.
my @functions = (
    [ 'choi_from_kraus',         'd_in:D d_out:D kraus:c out:C' ],
    [ 'choi_of_unitary',         'd:D u:c out:C' ],
    [ 'choi_output_trace',       'd_in:D d_out:D j:c out:C' ],
    [ 'hermitian_eigenvalues',   'd:D a:c values:V' ],
    [ 'hermitian_eigen',         'd:D a:c values:V vectors:C' ],
    [ 'psd_sqrt',                'd:D a:c out:C' ],
    [ 'diamond_bounds',          'd_in:D d_out:D j:c out:B' ],
    [ 'diamond_distance_bounds', 'd_in:D d_out:D j1:c j2:c out:B' ],
    [ 'trace_norm',              'd:D a:c out:S' ],
    [ 'operator_norm',           'd:D a:c out:S' ],
    [ 'helstrom_success',        'd:D prior:R rho:c sigma:c out:S' ],
    [ 'schatten_norm',           'd:D a:c p:R out:S' ],
    [ 'state_fidelity',          'd:D rho:c sigma:c out:S' ],
    [ 'pauli_diagonal_diamond',  'n:D c:r out:S' ],
    [ 'pauli_channel_diamond',   'n:D p:r q:r out:S' ],
    [ 'qubit_ptm_diamond',       'a:r b:r out:S' ],
    [ 'depolarizing_diamond',    'd:D p:R q:R out:S' ],
    [ 'weyl_channel_diamond',    'd:D p:r q:r out:S' ],
    [ 'dephasing_diamond',       'd:D p:R q:R out:S' ],
    [ 'weyl_channel_choi',       'd:D p:r out:C' ],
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

All functions below have an C<_f32> twin. Arguments follow Rust order.
Complex entries are C<[re, im]> pairs, and matrices are row-major array references.
Output arrays must be pre-sized; they are filled only on success and returned.
C<hermitian_eigen> returns an array reference containing both output arrays.
Bounds return a hash reference with C<lower> and C<upper>. Other results are scalars.
Dimensions are at most 16, with C<d_in * d_out E<lt>= 16> for Choi matrices.

=head1 FUNCTIONS

=head2 choi_from_kraus / choi_from_kraus_f32

C<choi_from_kraus(d_in, d_out, kraus, out)> calls the corresponding C function.

=head2 choi_of_unitary / choi_of_unitary_f32

C<choi_of_unitary(d, u, out)> calls the corresponding C function.

=head2 choi_output_trace / choi_output_trace_f32

C<choi_output_trace(d_in, d_out, j, out)> calls the corresponding C function.

=head2 hermitian_eigenvalues / hermitian_eigenvalues_f32

C<hermitian_eigenvalues(d, a, values)> calls the corresponding C function.

=head2 hermitian_eigen / hermitian_eigen_f32

C<hermitian_eigen(d, a, values, vectors)> calls the corresponding C function.

=head2 psd_sqrt / psd_sqrt_f32

C<psd_sqrt(d, a, out)> calls the corresponding C function.

=head2 diamond_bounds / diamond_bounds_f32

C<diamond_bounds(d_in, d_out, j)> calls the corresponding C function.

=head2 diamond_distance_bounds / diamond_distance_bounds_f32

C<diamond_distance_bounds(d_in, d_out, j1, j2)> calls the corresponding C function.

=head2 trace_norm / trace_norm_f32

C<trace_norm(d, a)> calls the corresponding C function.

=head2 operator_norm / operator_norm_f32

C<operator_norm(d, a)> calls the corresponding C function.

=head2 helstrom_success / helstrom_success_f32

C<helstrom_success(d, prior, rho, sigma)> calls the corresponding C function.

=head2 schatten_norm / schatten_norm_f32

C<schatten_norm(d, a, p)> calls the corresponding C function.

=head2 state_fidelity / state_fidelity_f32

C<state_fidelity(d, rho, sigma)> calls the corresponding C function.

=head2 pauli_diagonal_diamond / pauli_diagonal_diamond_f32

C<pauli_diagonal_diamond(n, c)> calls the corresponding C function.

=head2 pauli_channel_diamond / pauli_channel_diamond_f32

C<pauli_channel_diamond(n, p, q)> calls the corresponding C function.

=head2 qubit_ptm_diamond / qubit_ptm_diamond_f32

C<qubit_ptm_diamond(a, b)> calls the corresponding C function.

=head2 depolarizing_diamond / depolarizing_diamond_f32

C<depolarizing_diamond(d, p, q)> calls the corresponding C function.

=head2 weyl_channel_diamond / weyl_channel_diamond_f32

C<weyl_channel_diamond(d, p, q)> calls the corresponding C function.

=head2 dephasing_diamond / dephasing_diamond_f32

C<dephasing_diamond(d, p, q)> calls the corresponding C function.

=head2 weyl_channel_choi / weyl_channel_choi_f32

C<weyl_channel_choi(d, p, out)> calls the corresponding C function.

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
