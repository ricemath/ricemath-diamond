# Each language has each function of the C header (tools/check_language_functions.py).
step "language function parity"
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --self-test
step "C library exports equal the header"
cargo build --offline --locked $J --release -p ricemath-diamond-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_diamond_capi.so
