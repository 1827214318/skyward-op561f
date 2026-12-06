#!/bin/sh
# Build only; never accesses Android partitions or invokes su/adb.
set -eu
: "${SKYWARD_SOURCE:?Set SKYWARD_SOURCE to the repository root}"
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to Android NDK r29}"
: "${SKYWARD_ANDROID_RUNTIME_DIR:?Set SKYWARD_ANDROID_RUNTIME_DIR to the verified runtime directory}"
: "${SKYWARD_HOST_CLANG:=clang}"
: "${SKYWARD_HOST_AR:=llvm-ar}"
: "${CARGO_TARGET_DIR:=$SKYWARD_SOURCE/target}"
: "${SKYWARD_JOBS:=4}"
command -v "$SKYWARD_HOST_CLANG" >/dev/null
command -v "$SKYWARD_HOST_AR" >/dev/null
command -v ld.lld >/dev/null
SKYWARD_HOST_RESOURCE_DIR=$("$SKYWARD_HOST_CLANG" -print-resource-dir)
export SKYWARD_HOST_CLANG SKYWARD_HOST_RESOURCE_DIR SKYWARD_ANDROID_RUNTIME_DIR ANDROID_NDK_HOME
export CARGO_TARGET_DIR
python3 "$SKYWARD_SOURCE/tools/fetch_android_runtimes.py" --out "$SKYWARD_ANDROID_RUNTIME_DIR" --verify-only
export CC_aarch64_linux_android="$SKYWARD_SOURCE/tools/clang_android_phone.sh"
export AR_aarch64_linux_android="$SKYWARD_HOST_AR"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
set --
if [ "${SKYWARD_OFFLINE:-0}" = 1 ]; then set -- --offline; fi
cargo build --locked "$@" --manifest-path "$SKYWARD_SOURCE/Cargo.toml" \
  --target aarch64-linux-android --release -p skyward -j "$SKYWARD_JOBS"
printf '%s\n' "Built $CARGO_TARGET_DIR/aarch64-linux-android/release/skyward; no device was flashed."
