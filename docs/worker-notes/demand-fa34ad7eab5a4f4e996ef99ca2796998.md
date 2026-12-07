# Worker notes: DIAMOND-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package (package.json files/publishConfig/engines, no private),
let load() with no argument read ricemath_diamond_wasm.wasm next to diamond.js, add wasm/build-npm.sh,
wasm/js/README.md, .github/workflows/npm.yml (OIDC only, pinned shas) and wasm/tests/package.mjs (npm pack + install offline).
check-types.mjs asserts "private": true; it must change to assert the publish fields instead.

- read diamond.js, package.json, check-types.mjs, replay.mjs, gate.sh wasm steps; now editing.
- wrote package.json, load() with no argument, d.ts, build-npm.sh, README, npm.yml, package.mjs, .gitignore.
- chmod +x was refused: mode set with git update-index --chmod=+x; tests call it with bash.
- package.mjs failed: cargo not on PATH (added $HOME/.cargo/bin as gate.sh does), then 1 MB execFileSync buffer (raised).
- package.mjs passes (2 tests, ~1 s warm); tsc lint and check-types.mjs pass. Next: full gate.
- package.mjs is not wired into tools/gate.sh: tools/ is outside the task scope; npm.yml runs it.
- tools/gate.sh: GATE GREEN. docs/worker-notes/commit-msg.txt is the commit message file (worker notes folder). Done.
- 2026-12-07T23:07:43Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-fa34ad7eab5a4f4e996ef99ca2796998.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/diamond.d.ts, wasm/js/diamond.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
