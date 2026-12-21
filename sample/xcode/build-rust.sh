#!/bin/sh
# Xcode derleme öncesi adımı: örnek oyunun Rust kodunu bu platform için staticlib olarak derler.
set -e
export PATH="$HOME/.cargo/bin:$PATH"
case "$PLATFORM_NAME" in
  iphonesimulator) T=aarch64-apple-ios-sim ;;
  *) T=aarch64-apple-ios ;;
esac
# RUST_CRATE (derleme ayarı): rust = motorsuz örnek, bevy = Bevy örneği
cd "$SRCROOT/../${RUST_CRATE:-rust}"
# Xcode'un ortamı (SDKROOT, IPHONEOS_DEPLOYMENT_TARGET…) cargo'yu şaşırtmasın
env -u SDKROOT -u LIBRARY_PATH cargo rustc --release --lib --crate-type staticlib --target $T
mkdir -p "$BUILT_PRODUCTS_DIR"
cp "target/$T/release/libveriset_ads_sample.a" "$BUILT_PRODUCTS_DIR/libsample_${RUST_CRATE:-rust}.a"
