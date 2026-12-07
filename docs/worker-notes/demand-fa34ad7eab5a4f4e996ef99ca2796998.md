# Worker notes: DIAMOND-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package (package.json files/publishConfig/engines, no private),
let load() with no argument read ricemath_diamond_wasm.wasm next to diamond.js, add wasm/build-npm.sh,
wasm/js/README.md, .github/workflows/npm.yml (OIDC only, pinned shas) and wasm/tests/package.mjs (npm pack + install offline).
check-types.mjs asserts "private": true; it must change to assert the publish fields instead.

- read diamond.js, package.json, check-types.mjs, replay.mjs, gate.sh wasm steps; now editing.
