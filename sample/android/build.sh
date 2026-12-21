#!/bin/sh
# Örnek APK: Rust kütüphanesini NDK ile derler, jniLibs'e koyar, Gradle ile paketler.
set -e
cd "$(dirname "$0")"
. ../ndk-env.sh
# BEVY=1: motorsuz akış yerine sample/bevy (DefaultPlugins + AdsPlugin) paketlenir; kütüphane adı aynıdır.
SRC=../rust; [ -n "$BEVY" ] && SRC=../bevy
(cd $SRC && cargo build --release --target aarch64-linux-android)
mkdir -p app/src/main/jniLibs/arm64-v8a
cp $SRC/target/aarch64-linux-android/release/libveriset_ads_sample.so app/src/main/jniLibs/arm64-v8a/
gradle -q ${ANDROID_GAD_APP_ID:+-PgadAppId=$ANDROID_GAD_APP_ID} :app:assembleDebug :app:assembleRelease
echo "APK: $(pwd)/app/build/outputs/apk/debug/app-debug.apk"
echo "APK (R8): $(pwd)/app/build/outputs/apk/release/app-release.apk"
