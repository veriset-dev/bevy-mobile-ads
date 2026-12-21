#!/bin/sh
# Örneğin Info.plist'inden Xcode sürümünü üretir: GAD kimliği ve paket adları derleme ayarından gelir.
sed -e 's#<string>ca-app-pub-3940256099942544~1458002511</string>#<string>$(GAD_APPLICATION_ID)</string>#' \
    -e 's#<key>CFBundleExecutable</key><string>VerisetSample</string>#<key>CFBundleExecutable</key><string>$(EXECUTABLE_NAME)</string>#' \
    -e 's#<key>CFBundleIdentifier</key><string>org.veriset.ads.sample</string>#<key>CFBundleIdentifier</key><string>$(PRODUCT_BUNDLE_IDENTIFIER)</string>#' \
    ../ios/Info.plist > Info.plist
# Bevy örneği: sahne temsilcisi bevy-main.m'deki BevyScene (winit 0.30 sahne kullanmaz; kabuk pencereyi bağlar).
cp Info.plist Info-bevy.plist
/usr/libexec/PlistBuddy -c "Set :UIApplicationSceneManifest:UISceneConfigurations:UIWindowSceneSessionRoleApplication:0:UISceneDelegateClassName BevyScene" Info-bevy.plist
# Xcode örneği takip iznini (ATT) sorar: UI testi bu pencereyi de dener. Anahtar varsa köprü izin formundan sonra bir kez sorar.
/usr/libexec/PlistBuddy -c "Add :NSUserTrackingUsageDescription string 'Reklamları ilgi alanlarınıza göre seçmek için kullanılır.'" Info.plist
