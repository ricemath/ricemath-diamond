# The plain calls give the same bits on ARM64 as on x86-64 (tests/plain_api.rs).
step "plain API pins on ARM64"
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L ${QEMU_LD_PREFIX:-/usr/aarch64-linux-gnu}" \
  cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --test plain_api
