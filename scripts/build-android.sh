#!/usr/bin/env bash
# Builds the provider for Android, as package/CMakeLists.txt links it: a static library for each of
# the ABIs NitroUI builds, arm64-v8a for phones and x86_64 for the emulator.
#
# The library is built on its own, as a staticlib: built alongside the rlib the tests use, it would
# skip link-time optimisation. The debug information and the LLVM bitcode Rust's prebuilt libraries
# come with are stripped, with the NDK's llvm-objcopy.
#
#   scripts/build-android.sh
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo > /dev/null || source "$HOME/.cargo/env"
sdk=${ANDROID_HOME:-$HOME/Library/Android/sdk}
ndk=${ANDROID_NDK_HOME:-$(find "$sdk/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1)}
objcopy=$(find "$ndk/toolchains/llvm/prebuilt" -path "*/bin/llvm-objcopy" | head -1)
if [ -z "$objcopy" ]; then
  echo "No llvm-objcopy in the NDK at $ndk: set ANDROID_NDK_HOME" >&2
  exit 1
fi
library=libnitro_ui_taffy_layout.a
for pair in aarch64-linux-android:arm64-v8a x86_64-linux-android:x86_64; do
  target=${pair%%:*}
  abi=${pair##*:}
  cargo rustc --release --quiet --lib --crate-type staticlib --target "$target"
  mkdir -p "package/android/$abi"
  "$objcopy" --strip-debug --remove-section=.llvmbc --remove-section=.llvmcmd \
    "target/$target/release/$library" "package/android/$abi/$library"
done
du -sh package/android/*/
