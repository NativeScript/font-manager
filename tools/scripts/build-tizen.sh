#!/bin/bash
# Builds libfontmanager.so for Samsung TVs from the Linux crate into
# packages/font-manager/platforms/tizen.
#
# TVs run 32-bit ARM code with floats passed in integer registers. Needs
# `rustup target add armv7-unknown-linux-gnueabi`, and TIZEN_CC set to a C compiler for it that uses a
# sysroot with glibc 2.30 or older and libfontconfig.so.1.
#
# Usage: TIZEN_CC=<compiler> tools/scripts/build-tizen.sh [--debug]
set -euo pipefail
cd "$(dirname "$0")/../.."

PROFILE=release
[ "${1:-}" = "--debug" ] && PROFILE=debug

command -v "${TIZEN_CC:-}" >/dev/null || { echo "set TIZEN_CC to a C compiler for the TV" >&2; exit 1; }

# Keeps the paths of the machine that built it out of the library.
export RUSTFLAGS="--remap-path-prefix=$(rustc --print sysroot)=rust --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$PWD=font-manager"

TARGET=armv7-unknown-linux-gnueabi
CRATE=packages/font-manager/src-native/linux
OUT=packages/font-manager/platforms/tizen
FLAGS=()
[ "$PROFILE" = release ] && FLAGS+=(--release)

CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABI_LINKER="$TIZEN_CC" \
    cargo build --manifest-path "$CRATE/Cargo.toml" --target $TARGET ${FLAGS[@]+"${FLAGS[@]}"}
mkdir -p "$OUT/lib" "$OUT/include"
install -m 755 "$CRATE/target/$TARGET/$PROFILE/libfontmanager.so" "$OUT/lib/libfontmanager.so"
cp "$CRATE/include/font_manager.h" "$OUT/include/"
echo "built $OUT/lib/libfontmanager.so ($PROFILE)"
