# Worker notes demand-f7a6bafabcf844e4b84e9f66c6c7c1b5
- Goal: Perl tarball tests pass without C lib; gate.sh must still run them (not skip).
- Review says gate.sh now exits 2 (Perl tests / error tests). Plan: run gate, read gate.sh and perl/t, fix skips and Makefile.PL NAME/VERSION_FROM.
- 2026-12-17T08:24:32Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f7a6bafabcf844e4b84e9f66c6c7c1b5.md.
- 2026-12-17T08:25:33Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-f7a6bafabcf844e4b84e9f66c6c7c1b5.md.
- 2026-12-17T08:26:33Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-f7a6bafabcf844e4b84e9f66c6c7c1b5.md.
- 2026-12-17T08:30:04Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/worker-notes/demand-f7a6bafabcf844e4b84e9f66c6c7c1b5.md, perl/t/10-replay.t.
- Fixed perlcritic: 10-replay.t sub wrap; 04-pages.t loop moved to subs. Rerunning gate.
