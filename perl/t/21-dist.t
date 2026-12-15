package main;
use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use Cwd        qw(getcwd);
use File::Temp qw(tempdir);

# Tests run from the repository root (prove -I perl/lib -r perl/t).
my $root = -d 'perl' ? 'perl' : q{.};
plan( skip_all => 'repository checkout required' ) if !-d 'perl' || ( !-d '.git' && !-f '.git' );

my $have_make = system('make --version >/dev/null 2>&1') == 0;
skip_all('make is not installed') if !$have_make;

my $tmp = tempdir( CLEANUP => 1 );
my $src = "$tmp/perl";
my $rc  = system( 'cp', '-R', $root, $src );
is( $rc, 0, 'copy of perl/ outside the tree' );

my $here = getcwd();
chdir $src or croak "chdir: $!";
my $ok = 1;
for my $cmd ( [ $^X, 'Makefile.PL' ], [ 'make', 'distcheck' ], [ 'make', 'dist' ] ) {
    $rc = system( join q{ }, @{$cmd}, '>', "$tmp/log", '2>&1' );
    is( $rc, 0, "@{$cmd} works" ) or $ok = 0;
    last if !$ok;
}
chdir $here or croak "chdir: $!";
my @tar = glob "$src/*.tar.gz";
is( scalar @tar,               1, 'make dist made one tarball' );
is( [ map {s{.*/}{}rx} @tar ], ['Math-RiceMath-Diamond-v0.1.1.tar.gz'], 'tarball name' );

done_testing;
1;
