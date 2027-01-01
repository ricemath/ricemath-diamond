step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
node --test capi/tests/number_forms.mjs
node --test tests/capi_symbols.mjs
node --test tests/xll_number_forms.mjs
python3 -I tools/gen_wasm_number_forms.py --check
step "WebAssembly number forms: inventory, examples and boundaries"
node --test wasm/tests/number-forms.mjs
tsc --noEmit --strict --target ES2022 --module NodeNext wasm/tests/number-form-types.ts
python3 -I tools/gen_python_forms.py --check
