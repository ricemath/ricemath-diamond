# Run after the main gate has built the wasm module and the native transcript.
step "WebAssembly number forms: inventory, examples and boundaries"
node --test wasm/tests/number-forms.mjs
