#!/bin/bash
# Builds libfontmanager.so for HarmonyOS (arm64 and x86_64) from the Linux crate into
# packages/font-manager/platforms/harmonyos.
#
# Needs the OpenHarmony native SDK (DevEco Studio's by default, else OHOS_SDK_NATIVE) and
# `rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos`.
#
# Usage: [ARCHES="arm64 x64"] tools/scripts/build-harmonyos.sh [--debug]
set -euo pipefail
cd "$(dirname "$0")/../.."

PROFILE=release
[ "${1:-}" = "--debug" ] && PROFILE=debug

SDK="${OHOS_SDK_NATIVE:-/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/native}"

# Keeps the paths of the machine that built it out of the library.
export RUSTFLAGS="--remap-path-prefix=$(rustc --print sysroot)=rust --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo --remap-path-prefix=$PWD=font-manager"

CRATE=packages/font-manager/src-native/linux
OUT=packages/font-manager/platforms/harmonyos
FLAGS=()
[ "$PROFILE" = release ] && FLAGS+=(--release)

for ARCH in ${ARCHES:-arm64 x64}; do
    case "$ARCH" in
        arm64) TARGET=aarch64-unknown-linux-ohos ;;
        x64) TARGET=x86_64-unknown-linux-ohos ;;
        *) echo "unknown architecture: $ARCH" >&2; exit 1 ;;
    esac
    LINKER="$SDK/llvm/bin/$TARGET-clang"
    [ -x "$LINKER" ] || { echo "no OpenHarmony native SDK in $SDK: set OHOS_SDK_NATIVE" >&2; exit 1; }
    env "CARGO_TARGET_$(echo "${TARGET//-/_}" | tr '[:lower:]' '[:upper:]')_LINKER=$LINKER" \
        cargo build --manifest-path "$CRATE/Cargo.toml" --target $TARGET ${FLAGS[@]+"${FLAGS[@]}"}
    mkdir -p "$OUT/lib/$ARCH"
    install -m 755 "$CRATE/target/$TARGET/$PROFILE/libfontmanager.so" "$OUT/lib/$ARCH/libfontmanager.so"
    echo "built $OUT/lib/$ARCH/libfontmanager.so ($PROFILE)"
done

mkdir -p "$OUT/include"
cp "$CRATE/include/font_manager.h" "$OUT/include/"
