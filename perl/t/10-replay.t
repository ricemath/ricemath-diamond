package main;
use strict;
use warnings;
use Test2::V0;
use FindBin    qw($Bin);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
use lib "$Bin/lib";

if ( !$ENV{RICEMATH_DIAMOND_RESULTS} && !-d "$Bin/../../.git" && !-f "$Bin/../../.git" ) {
    plan( skip_all => 'repository checkout required' );
}

# Given no results path, fail before loading the native library.
my $path = $ENV{RICEMATH_DIAMOND_RESULTS}
    // die "RICEMATH_DIAMOND_RESULTS must name the native fixture results\n";
require Replay;

# Given native fixture results, every public call must preserve status, bits and field.
my $report = Replay::run($path);
note($_) for @{ $report->{differences} };
note("Replayed $report->{rows} rows; $report->{equal} equal; $report->{failed} differences");
is( $report->{failed}, 0, 'every R line has equal status, result bits and detail field' );

# Given the complete stream, its END count and function coverage must agree.
is( $report->{rows},    $report->{end}, 'R count equals END' );
is( $report->{missing}, [],             'every public function has a row in each precision' );

# Given an unset results variable, a fresh test process fails with its name.
{
    local %ENV = %ENV;
    delete $ENV{RICEMATH_DIAMOND_RESULTS};
    my $err = gensym;
    my $pid = open3( my $in, my $out, $err, $^X, '-I', "$Bin/../lib", "$Bin/10-replay.t" );
    close $in;
    my $stdout = do { local $/ = undef; <$out> };
    close $out;
    my $stderr = do { local $/ = undef; <$err> };
    close $err;
    waitpid $pid, 0;
    isnt( $?, 0, 'unset results variable fails' );
    like( $stderr, qr/RICEMATH_DIAMOND_RESULTS/x, 'failure names the required variable' );
    unlike( $stdout, qr/^ok\s/mx, 'unset variable cannot report a passing replay' );
}
done_testing;
1;
