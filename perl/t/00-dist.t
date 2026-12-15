package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Find;

# Tests run from the repository root (prove -I perl/lib -r perl/t).
my $root = -d 'perl'       ? 'perl' : '.';
my $top  = $root eq 'perl' ? q{.}   : q{..};

my $generated = qr{\A(?:META\.(?:yml|json)|MYMETA\..*)\z}x;
my $built     = qr{\A(?:Makefile(?:\.old)?|pm_to_blib|blib/.*)\z}x;
my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            ( my $rel = $File::Find::name ) =~ s{\A\Q$root\E/}{}x;
            return if $rel =~ $generated || $rel =~ $built;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
my %listed;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line !~ /\S/x;
    $line         =~ s/\s{2,}.*\z//x;
    next if $line =~ m{\AMETA\.(?:yml|json)\z}x;
    $listed{$line} = 1;
}
close $fh;

is( [ sort grep { !$listed{$_} } keys %on_disk ],  [], 'every file of perl/ is in MANIFEST' );
is( [ sort grep { !-e "$root/$_" } keys %listed ], [], 'every MANIFEST line exists' );

require Math::RiceMath::Diamond;
if ( -f "$top/Cargo.toml" ) {
    open my $cargo, '<', "$top/Cargo.toml" or croak "Cargo.toml: $!";
    my ($version) = map { /\Aversion\s*=\s*"([^"]+)"/x ? $1 : () } <$cargo>;
    close $cargo;
    ( my $have = $Math::RiceMath::Diamond::VERSION ) =~ s/\Av//x;
    is( $have, $version, 'VERSION equals Cargo.toml' );
}
ok( Math::RiceMath::Diamond->can('import'), 'the module loads' );

done_testing;

1;
