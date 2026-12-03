#!/usr/bin/env bash
# Builds the provider for iOS devices and the simulator, as the xcframework package/Package.swift
# links: arm64 for devices, and arm64 and x86_64 for the simulator on Apple silicon and Intel Macs.
#
# The library is built on its own, as a staticlib: built alongside the rlib the tests use, it would
# skip link-time optimisation. The debug information Rust's standard library comes with is stripped.
#
#   scripts/build-ios.sh
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo > /dev/null || source "$HOME/.cargo/env"
library=libnitro_ui_taffy_layout.a
output=package/ios/NitroUITaffyLayout.xcframework
for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
  IPHONEOS_DEPLOYMENT_TARGET=16.0 cargo rustc --release --quiet --lib --crate-type staticlib --target "$target"
  xcrun strip -S "target/$target/release/$library"
done
simulator=target/ios-simulator
mkdir -p "$simulator"
lipo -create target/aarch64-apple-ios-sim/release/$library target/x86_64-apple-ios/release/$library \
  -output "$simulator/$library"
rm -rf "$output"
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/$library \
  -library "$simulator/$library" \
  -output "$output" > /dev/null
du -sh "$output"/*/
