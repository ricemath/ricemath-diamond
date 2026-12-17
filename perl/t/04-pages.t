package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use File::Temp qw(tempdir);

# Tests run from the repository root (prove -I perl/lib -r perl/t).
# Run with --update to write the real output of each example into docs/perl.md.
my $update = grep { $_ eq '--update' } @ARGV;
my $root   = -d 'perl' ? q{.} : q{..};
my $page   = "$root/docs/perl.md";
my $lib    = File::Spec->rel2abs("$root/perl/lib");

plan( skip_all => 'repository checkout required' ) if !-f $page;

# Given no native library or no FFI::Platypus, the examples cannot run: skip with the reason.
my $have_native = eval { Math::RiceMath::Diamond::FFI::find_library(); 1 }
    && eval { require FFI::Platypus; 1 };
plan( skip_all => 'native library and FFI::Platypus required' ) if !$have_native;

open my $fh, '<', $page or croak "$page: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh;

my $pair = qr/```perl\n([^`]*)```\n\n```text\n([^`]*)```/x;
my @found;
while ( $text =~ /$pair/gx ) {
    push @found, [ $1, $2 ];
}

# Two programs in Quick start, and 23 function sections.
is( scalar @found, 25, 'docs/perl.md has 25 examples with an output block' );

my @outputs = run_examples( \@found, $lib, $update );
write_examples( $page, $text, $pair, \@found, \@outputs ) if $update;

my @labels = ( 'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method' );
my @heads  = ( $text =~ /^\#\#\#[ ]`(\w+)`$/gmx );
is( scalar @heads, 23, 'docs/perl.md has 23 function sections' );
for my $name (@heads) {
    my ($body) = $text =~ /^\#\#\#[ ]`\Q$name\E`\n(.*?)(?=^\#\#)/msx;
    my $pos = 0;
    my @missing;
    for my $label (@labels) {
        my $at = index $body, "- **$label:**", $pos;
        if ( $at < 0 ) { push @missing, $label; next; }
        $pos = $at + 1;
    }
    is( \@missing, [], "section $name has every part in order" );
}

done_testing;

# Runs each example in its own perl process and checks its output unless updating the page.
sub run_examples {
    my ( $found, $lib, $update ) = @_;
    my $dir = tempdir( CLEANUP => 1 );
    my @outputs;
    for my $i ( 0 .. $#{$found} ) {
        my $file = "$dir/example$i.pl";
        open my $out, '>', $file or croak "$file: $!";
        print {$out} $found->[$i][0] or croak "$file: $!";
        close $out                   or croak "$file: $!";
        open my $run, '-|', $^X, ( map {"-I$_"} $lib, @INC ), $file or croak "run $file: $!";
        my $got = do { local $/ = undef; <$run> };
        close $run or croak "example $i failed: $?";
        push @outputs, $got;

        if ( !$update ) {
            is( $got, $found->[$i][1], "example " . ( $i + 1 ) . ' prints what the page shows' );
        }
    }
    return @outputs;
}

# Writes the real output of each example back into the page.
sub write_examples {
    my ( $page, $text, $pair, $found, $outputs ) = @_;
    my $n = 0;
    $text =~ s{$pair}{"```perl\n$found->[$n][0]```\n\n```text\n" . $outputs->[$n++] . '```'}gex;
    open my $out, '>', $page or croak "$page: $!";
    print {$out} $text or croak "$page: $!";
    close $out         or croak "$page: $!";
    return;
}

1;
