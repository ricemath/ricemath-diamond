# Assistant discovery uses the same release C library as the Python binding checks.
step "assistant catalogue: coverage, examples, search and negative self-tests"
export RICEMATH_DIAMOND_LIB="$PWD/target/release/libricemath_diamond_capi.so"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathdiamond --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathdiamond
node --test tests/assistant.mjs
step "assistant catalogue: resource in the installed wheel"
ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" ASSISTANT_INSTALLED=1 node --test tests/assistant.mjs
