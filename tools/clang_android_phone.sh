#!/bin/sh
# Ubuntu arm64 host Clang + NDK sysroot + verified Android runtimes.
set -eu
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to Android NDK r29}"
: "${SKYWARD_ANDROID_RUNTIME_DIR:?Run tools/fetch_android_runtimes.py and set its output directory}"
: "${SKYWARD_HOST_CLANG:=clang}"
: "${SKYWARD_HOST_RESOURCE_DIR:=$("$SKYWARD_HOST_CLANG" -print-resource-dir)}"
NDK_SYSROOT="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
[ -d "$NDK_SYSROOT/usr/include" ] || { echo 'NDK sysroot not found' >&2; exit 1; }
[ -d "$SKYWARD_HOST_RESOURCE_DIR/include" ] || { echo 'Host Clang headers not found' >&2; exit 1; }
exec "$SKYWARD_HOST_CLANG" \
  --target=aarch64-linux-android30 \
  --sysroot="$NDK_SYSROOT" \
  -fuse-ld=lld \
  -resource-dir="$SKYWARD_ANDROID_RUNTIME_DIR" \
  -isystem "$SKYWARD_HOST_RESOURCE_DIR/include" \
  -L"$SKYWARD_ANDROID_RUNTIME_DIR/lib/linux/aarch64" \
  "$@"
