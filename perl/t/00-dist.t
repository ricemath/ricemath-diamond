use strict;
use warnings;
use Test2::V0;
use File::Find;

# Tests run from the repository root (prove -I perl/lib -r perl/t).
my $root = -d 'perl' ? 'perl' : '.';
my $top  = $root eq 'perl' ? q{.} : q{..};

my %on_disk;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            ( my $rel = $File::Find::name ) =~ s{\A\Q$root\E/}{};
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', "$root/MANIFEST" or die "MANIFEST: $!";
my %listed = map { chomp; $_ => 1 } grep { /\S/ } <$fh>;
close $fh;

is( [ sort grep { !$listed{$_} } keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ sort grep { !-e "$root/$_" } keys %listed ], [], 'every MANIFEST line exists' );

open my $cargo, '<', "$top/Cargo.toml" or die "Cargo.toml: $!";
my ($version) = map { /\Aversion\s*=\s*"([^"]+)"/ ? $1 : () } <$cargo>;
close $cargo;

require Math::RiceMath::Diamond;
is( $Math::RiceMath::Diamond::VERSION, $version, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Diamond->can('import'), 'the module loads' );

done_testing;
