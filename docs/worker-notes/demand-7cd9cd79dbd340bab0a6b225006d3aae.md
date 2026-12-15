Plan: rewrite the POD of Diamond.pm with the 13 CPAN sections, taken from docs/perl.md.
Added perl/t/22-pod.t and listed it in perl/MANIFEST.
Done: 74 =head2 entries (37 functions and their _f32 twins). podchecker is clean with -warnings -warnings. t/22-pod.t passes.
Not run here: native library absent (SYNOPSIS execution skipped), perltidy and perlcritic not installed, tools/gate.sh not run.
