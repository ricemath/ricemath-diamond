package Math::RiceMath::Diamond::FFI::Detail;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(qw(sint32 code uint32 set uint64 expected uint64 found uint64 index double expected_value double found_value), 'string(32)'=>'field','string(128)'=>'reason');
package Math::RiceMath::Diamond::FFI::Bounds;
use FFI::Platypus::Record;
record_layout_1(qw(double lower double upper));
package Math::RiceMath::Diamond::FFI::Bounds32;
use FFI::Platypus::Record;
record_layout_1(qw(float lower float upper));
package Math::RiceMath::Diamond::FFI::Complex;
use FFI::Platypus::Record;
record_layout_1(qw(double re double im));
package Math::RiceMath::Diamond::FFI::Complex32;
use FFI::Platypus::Record;
record_layout_1(qw(float re float im));
package Math::RiceMath::Diamond::FFI;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename qw(dirname);
use File::Spec;
use Carp qw(croak);
use Math::RiceMath::Diamond::Error;
my $ffi;
sub load {
    return $ffi if $ffi;
    my $root=dirname(dirname(dirname(dirname(dirname(dirname(File::Spec->rel2abs(__FILE__)))))));
    my $default=File::Spec->catfile($root,'target','release','libricemath_diamond_capi'.($^O eq 'darwin'?'.dylib':'.so'));
    my $given=$ENV{RICEMATH_DIAMOND_LIB}; my $path=$given // $default;
    Math::RiceMath::Diamond::Error::LibraryNotFound->throw(message=>"library not found: RICEMATH_DIAMOND_LIB=".($given // '(unset)')."; default $default") if !-f $path;
    $ffi=FFI::Platypus->new(api=>2); $ffi->lib($path);
    return $ffi;
}
sub make {
    my ($symbol,$text,$wide)=@_; my $api=load();
    my $real=$wide?'float':'double'; my $format=$wide?'f*':'d*';
    my @args=map {[split /:/x,$_]} split /\s+/x,$text;
    my %types=(D=>'size_t',R=>$real);
    my @types=map { my $t=$_->[1]; exists $types{$t}?$types{$t}:$t =~ /[crCV]/x?('opaque','size_t'):'opaque' } @args;
    my $fn=$api->function($symbol,[@types,'record(Math::RiceMath::Diamond::FFI::Detail)']=>'sint32');
    return sub {
        my @given=@_; my (@native,@buffers,@outputs); my $single;
        for my $arg (@args) {
            my ($name,$kind)=@{$arg};
            if ($kind eq 'D' || $kind eq 'R') { push @native,shift @given; next; }
            if ($kind eq 'B') {
                my $class=__PACKAGE__.($wide?'::Bounds32':'::Bounds');
                $single=$class->new; push @native,$api->cast('record('.$class.')'=>'opaque',$single); next;
            }
            my $items=$kind eq 'S'?[0]:shift @given;
            croak "$name must be an array reference" if ref $items ne 'ARRAY';
            my @values=map {ref $_ eq 'ARRAY'?@{$_}:$_} @{$items};
            push @buffers,pack($format,@values?@values:(0,0));
            my ($ptr)=scalar_to_buffer($buffers[-1]); push @native,$ptr;
            push @native,scalar @{$items} if $kind ne 'S';
            push @outputs,[$items,\$buffers[-1],$kind] if $kind =~ /[CVS]/x;
        }
        croak 'too many arguments' if @given;
        warn join(q{,},@native),qq{ buffers },join(q{,},map {length $_} @buffers),qq{\n}; my $detail=Math::RiceMath::Diamond::FFI::Detail->new;
        Math::RiceMath::Diamond::Error::check($fn->call(@native,$detail),$detail);
        for my $out (@outputs) {
            my ($items,$buffer,$kind)=@{$out}; my @v=unpack $format,${$buffer};
            @{$items}=$kind eq 'C'?map {[splice @v,0,2]} 1..@{$items}:splice @v,0,scalar @{$items};
        }
        return {lower=>$single->lower,upper=>$single->upper} if $single;
        return $outputs[0][0][0] if @outputs && $outputs[0][2] eq 'S';
        return @outputs==1?$outputs[0][0]:[map {$_->[0]} @outputs];
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Diamond::FFI - internal Platypus loader and ABI records

=head1 DESCRIPTION

Uses C<RICEMATH_DIAMOND_LIB> when set, otherwise the repository's
C<target/release/libricemath_diamond_capi.so> (C<.dylib> on macOS).
Each call owns its buffers and error detail. Record layouts follow the C header.

=cut
