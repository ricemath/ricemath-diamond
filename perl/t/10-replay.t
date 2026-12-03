package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";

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
done_testing;
1;
