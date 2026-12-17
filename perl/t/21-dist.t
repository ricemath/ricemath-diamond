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
is( [ map {s{.*/}{}rx} @tar ], ['Math-RiceMath-Diamond-v0.1.2.tar.gz'], 'tarball name' );

# Given no library variable, when make test runs in the unpacked tarball, then it
# passes and prints why the native tests are skipped.
SKIP: {
    skip( 'no tarball', 3 ) if @tar != 1;
    local %ENV = %ENV;
    delete @ENV{qw(RICEMATH_DIAMOND_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH)};
    my $out = "$tmp/unpacked";
    mkdir $out                                     or croak "mkdir: $!";
    system( 'tar', '-xzf', @tar, '-C', $out ) == 0 or croak 'tar failed';
    my ($dist) = glob "$out/*";
    chdir $dist or croak "chdir: $!";
    is( system("'$^X' Makefile.PL >'$tmp/log' 2>&1"), 0, 'Makefile.PL works in the tarball' );
    open my $run, '-|', 'make test 2>&1' or croak "make: $!";
    my $text   = do { local $/ = undef; <$run> };
    my $status = close($run) ? 0 : 1;
    my $found  = system( $^X, '-Ilib', '-MMath::RiceMath::Diamond::FFI',
        '-e', 'exit !eval { Math::RiceMath::Diamond::FFI::find_library(); 1 }' ) == 0;
    chdir $here                                         or croak "chdir: $!";
    is( $status, 0, 'make test passes in the tarball' ) or diag($text);
    skip( 'a native library is installed on this machine', 1 ) if $found;
    like(
        $text,
        qr/skipped:[^\n]*RICEMATH_DIAMOND_LIB[^\n]*releases/x,
        'the skip names the variable and the download page'
    );
}

done_testing;
1;
