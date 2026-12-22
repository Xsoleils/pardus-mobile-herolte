#!/usr/bin/env bash
# Cross-compile the Pardus Pure Rust workspace for Samsung Galaxy S7 (aarch64, Pardus 23 sysroot)
set -euo pipefail

SYSROOT="${SYSROOT:-/home/gemini/pardus23-mobile-build/rootfs}"
export PATH="/root/.cargo/bin:$PATH"
export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_SYSROOT_DIR="$SYSROOT"
export PKG_CONFIG_LIBDIR="$SYSROOT/usr/lib/aarch64-linux-gnu/pkgconfig:$SYSROOT/usr/share/pkgconfig"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=--sysroot=$SYSROOT -C link-arg=-Wl,-rpath-link,$SYSROOT/usr/lib/aarch64-linux-gnu -C link-arg=-Wl,-rpath-link,$SYSROOT/lib/aarch64-linux-gnu"

cargo build --workspace --release --target aarch64-unknown-linux-gnu
OUT_DIR="${CARGO_TARGET_DIR:-target}/aarch64-unknown-linux-gnu/release"
ls -lh "$OUT_DIR"/pardus-pure-*
