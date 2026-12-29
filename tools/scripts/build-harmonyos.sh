#!/bin/bash
# Builds libfontmanager.so for HarmonyOS (arm64) from the Linux crate into
# packages/font-manager/platforms/harmonyos.
#
# Needs the OpenHarmony native SDK (DevEco Studio's by default, else OHOS_SDK_NATIVE) and
# `rustup target add aarch64-unknown-linux-ohos`.
#
# Usage: tools/scripts/build-harmonyos.sh [--debug]
set -euo pipefail
cd "$(dirname "$0")/../.."

PROFILE=release
[ "${1:-}" = "--debug" ] && PROFILE=debug

SDK="${OHOS_SDK_NATIVE:-/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/native}"
TARGET=aarch64-unknown-linux-ohos
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$SDK/llvm/bin/$TARGET-clang"
[ -x "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER" ] || { echo "no OpenHarmony native SDK in $SDK: set OHOS_SDK_NATIVE" >&2; exit 1; }

# Keeps the paths of the machine that built it out of the library.
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_RUSTFLAGS="--remap-path-prefix=$(rustc --print sysroot)=rust --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$PWD=font-manager"

CRATE=packages/font-manager/src-native/linux
FLAGS=()
[ "$PROFILE" = release ] && FLAGS+=(--release)
cargo build --manifest-path "$CRATE/Cargo.toml" --target $TARGET ${FLAGS[@]+"${FLAGS[@]}"}

OUT=packages/font-manager/platforms/harmonyos
mkdir -p "$OUT/lib/arm64" "$OUT/include"
install -m 755 "$CRATE/target/$TARGET/$PROFILE/libfontmanager.so" "$OUT/lib/arm64/libfontmanager.so"
cp "$CRATE/include/font_manager.h" "$OUT/include/"
echo "built $OUT/lib/arm64/libfontmanager.so ($PROFILE)"
