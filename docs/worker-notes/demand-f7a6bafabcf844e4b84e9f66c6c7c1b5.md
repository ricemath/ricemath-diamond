# Worker notes demand-f7a6bafabcf844e4b84e9f66c6c7c1b5
- Goal: Perl tarball tests pass without C lib; gate.sh must still run them (not skip).
- Review says gate.sh now exits 2 (Perl tests / error tests). Plan: run gate, read gate.sh and perl/t, fix skips and Makefile.PL NAME/VERSION_FROM.
