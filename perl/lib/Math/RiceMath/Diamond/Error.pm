package Math::RiceMath::Diamond::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;
my @fields
    = qw(status kind kind_name field reason position expected found index expected_value found_value);
for my $field (@fields) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install named accessors only.
    *{$field} = sub { return $_[0]->{$field}; };
}
my @classes = qw(InvalidInput NoValue NullPointer Panic UnknownError LibraryNotFound);
for my $name (@classes) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Set inheritance for fixed error classes.
    @{ __PACKAGE__ . "::${name}::ISA" } = (__PACKAGE__);
}

sub throw {
    my ( $class, %fields ) = @_;
    $fields{message} //= "$fields{kind_name}: $fields{field}: $fields{reason}";
    croak bless \%fields, $class;
}

sub check {
    my ( $status, $detail ) = @_;
    return if !$status;
    my @names  = qw(ok invalid_input no_value null_pointer panic unknown_error);
    my $kind   = $status & 255;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $names[$kind] // 'unknown',
        field     => $detail->field,
        reason    => $detail->reason,
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef
    );
    $fields{field}  =~ s/\x00.*//sx;
    $fields{reason} =~ s/\x00.*//sx;
    my $bit = 1;

    for my $name (qw(expected found index expected_value found_value)) {
        $fields{$name} = $detail->$name if $detail->set & $bit;
        $bit *= 2;
    }
    my $class = __PACKAGE__ . '::'
        . ( $kind >= 1 && $kind <= 5 ? $classes[ $kind - 1 ] : 'UnknownError' );
    $class->throw(%fields);
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::Diamond::Error - C status and caller-owned error details

=head1 DESCRIPTION

Errors stringify to a message and have accessors C<status>, C<kind>, C<kind_name>,
C<field>, C<reason> and C<position> (undef when no C parameter matches).
C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return
undef unless their C presence bit is set. C<throw> accepts named fields.
Subclasses are C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>,
C<UnknownError> and C<LibraryNotFound> under this package.

=cut
