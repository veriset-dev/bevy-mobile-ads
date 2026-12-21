#!/bin/sh
# Xcode projesi olmadan simülatör uygulaması: Rust staticlib + köprü (VerisetAds.m) + resmi xcframework'ler.
# Gerçek oyunda bunun yerine Xcode'a ios/ paketi eklenir (README).
# Gerçek cihaz: IOS_SIGN_ID="Apple Development: …" IOS_PROFILE=/yol/profil.mobileprovision ./build.sh device
set -e
cd "$(dirname "$0")"
ROOT=$(cd ../.. && pwd)
OUT=build; APP=$OUT/VerisetSample.app
if [ "$1" = device ]; then
  PLAT=iphoneos; TGT=arm64-apple-ios15.0; RT=aarch64-apple-ios; SLICE=ios-arm64
  : "${IOS_SIGN_ID:?cihaz için IOS_SIGN_ID gerekli}" "${IOS_PROFILE:?cihaz için IOS_PROFILE gerekli}"
else
  PLAT=iphonesimulator; TGT=arm64-apple-ios15.0-simulator; RT=aarch64-apple-ios-sim; SLICE=ios-arm64_x86_64-simulator
fi
SDK=$(xcrun --sdk $PLAT --show-sdk-path)
(cd "$ROOT/ios" && swift package resolve >/dev/null)
ART="$ROOT/ios/.build/artifacts"
GMA="$ART/swift-package-manager-google-mobile-ads/GoogleMobileAds/GoogleMobileAds.xcframework/$SLICE"
UMP="$ART/swift-package-manager-google-user-messaging-platform/UserMessagingPlatform/UserMessagingPlatform.xcframework/$SLICE"
# yalnız staticlib: köprü sembolleri son bağlamada gelir, cdylib iOS için bağlanamaz
(cd ../rust && cargo rustc --release --lib --crate-type staticlib --target $RT)
rm -rf "$OUT"; mkdir -p "$APP"
CF="-target $TGT -isysroot $SDK -fobjc-arc -fmodules -DDEBUG=1 -F$GMA -F$UMP"
xcrun clang $CF -I"$ROOT/ios/Sources/VerisetAds/include" -c "$ROOT/ios/Sources/VerisetAds/VerisetAds.m" -o $OUT/VerisetAds.o
xcrun clang $CF -c main.m -o $OUT/main.o
FW=""
for f in AdSupport AudioToolbox AVFoundation CFNetwork CoreGraphics CoreMedia CoreTelephony CoreVideo Foundation JavaScriptCore MarketplaceKit MediaPlayer MessageUI MobileCoreServices Network QuartzCore SafariServices Security StoreKit SystemConfiguration UIKit WebKit AppTrackingTransparency; do FW="$FW -framework $f"; done
xcrun clang -target $TGT -isysroot $SDK -ObjC $OUT/main.o $OUT/VerisetAds.o ../rust/target/$RT/release/libveriset_ads_sample.a \
  -L"$SDK/usr/lib/swift" -L"$(dirname "$(xcrun -f swiftc)")/../lib/swift/$PLAT" -F$GMA -F$UMP -framework GoogleMobileAds -framework UserMessagingPlatform $FW -lsqlite3 -lz -lc++ -o $APP/VerisetSample
cp Info.plist $APP/
# Gerçek AdMob uygulaması: IOS_GAD_APP_ID=ca-app-pub-…~… (varsayılan Google test uygulaması)
[ -n "$IOS_GAD_APP_ID" ] && /usr/libexec/PlistBuddy -c "Set :GADApplicationIdentifier $IOS_GAD_APP_ID" $APP/Info.plist
cp "$GMA/GoogleMobileAds.framework/PrivacyInfo.xcprivacy" $APP/ 2>/dev/null || true
if [ "$1" = device ]; then
  cp "$IOS_PROFILE" $APP/embedded.mobileprovision
  security cms -D -i "$IOS_PROFILE" > $OUT/profile.plist
  TEAM=$(/usr/libexec/PlistBuddy -c "Print :TeamIdentifier:0" $OUT/profile.plist)
  BID=$(/usr/libexec/PlistBuddy -c "Print :CFBundleIdentifier" Info.plist)
  cat > $OUT/ent.plist <<ENT
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>application-identifier</key><string>$TEAM.$BID</string>
  <key>com.apple.developer.team-identifier</key><string>$TEAM</string>
  <key>get-task-allow</key><true/>
</dict></plist>
ENT
  codesign -s "$IOS_SIGN_ID" --force --entitlements $OUT/ent.plist $APP
else
  codesign -s - --force $APP >/dev/null 2>&1
fi
echo "APP: $(pwd)/$APP"
