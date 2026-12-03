package Math::RiceMath::Diamond;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Diamond - diamond norm and related functions over the ricemath-diamond C library

=head1 SYNOPSIS

    use Math::RiceMath::Diamond;
    print "version $Math::RiceMath::Diamond::VERSION\n";

=head1 DESCRIPTION

This dist binds the C library built from C<capi/> with L<FFI::Platypus>.
Later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
