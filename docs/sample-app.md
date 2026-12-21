# Sample app

**English** · [Türkçe](tr/ornek-uygulama.md)

The `sample/` folder is a small app that exercises the bridges end to end. The ad flow is written in Rust (`sample/rust/src/lib.rs`) on the engine-agnostic `AdsCore`; the platform shells only open a window and advance the flow every frame.

| Folder | Contents |
|---|---|
| `sample/rust/` | Shared ad flow (Rust) |
| `sample/bevy/` | The same flow in a Bevy app: `DefaultPlugins` + `AdsPlugin` |
| `sample/android/` | GameActivity shell, Gradle project |
| `sample/ios/` | Objective-C shell and a build script that needs no Xcode project |
| `sample/xcode/` | Xcode project (XcodeGen), the path a real game would follow: the sample (`VerisetSampleXcode`), the Bevy sample (`VerisetBevyXcode`) and a UI test |
| `sample/ndk-env.sh` | Sets up the NDK toolchain and JDK 17 without cargo-ndk |

## Flow

When the app starts, it runs in order:

1. Consent flow and SDK start
2. Bottom banner
3. An interstitial after a few seconds
4. A rewarded ad once the interstitial closes (`RewardEarned` event)
5. Ad Inspector
6. Consent reset and the ad debug menu

Age treatment (teen), content rating (G), ad audio settings and the SSV identifier are also enabled. Every event is logged with the `VerisetSample` tag.

With `VERISET_SAMPLE_EXTRA=1` the app runs the second flow instead: the EEA consent form (debug geography), then a rewarded interstitial, an app open ad and the privacy options form; finally it resets consent, so the next launch shows the consent form again.

The Bevy sample (`sample/bevy/`) shows a banner, an interstitial and then a rewarded ad from Bevy systems; each event is logged with the `BEVY_ORNEK` prefix.

## Android

With a device connected:

```sh
sample/android/build.sh
adb install -r sample/android/app/build/outputs/apk/debug/app-debug.apk
adb logcat -s VerisetSample VerisetAds
```

The script builds both the debug APK and the shrunk (R8) release APK. `BEVY=1 sample/android/build.sh` packages the Bevy sample into the same shell instead. It uses Google's test app ID by default; for your own:

```sh
ANDROID_GAD_APP_ID="ca-app-pub-…~…" sample/android/build.sh
```

## iOS simulator

No Xcode project needed:

```sh
rustup target add aarch64-apple-ios-sim
sample/ios/build.sh
xcrun simctl install booted sample/ios/build/VerisetSample.app
xcrun simctl launch --console-pty booted org.veriset.ads.sample
```

The simulator has no touch tool, so the flow can be driven with environment variables:

| Variable | Effect |
|---|---|
| `SIMCTL_CHILD_VERISET_SAMPLE_FIRST=odul` | Show the rewarded ad first (`odul` is the sample's rewarded slot) |
| `SIMCTL_CHILD_VERISET_SAMPLE_DELAY=12` | Delay before the first full-screen ad (seconds) |
| `SIMCTL_CHILD_VERISET_SAMPLE_AUTOCLOSE=32` | Press the presented screen's own close button from code after N seconds (testing only) |

## iOS UI test

Flows that need taps (consent form, ATT, rewarded interstitial, app open ad, privacy options form, a tap on the game while the banner is visible) run as an XCUITest:

```sh
cd sample/xcode && ./gen-plist.sh && xcodegen generate
xcodebuild test -project VerisetSampleXcode.xcodeproj -scheme VerisetSampleXcode \
  -destination 'platform=iOS Simulator,name=iPhone 17'
```

The test runs the app in English and reads its progress from the app's own log. Run `xcrun simctl privacy booted reset all org.veriset.ads.sample` first so the ATT prompt appears again.

## Bevy sample on iOS

```sh
xcodebuild -project VerisetSampleXcode.xcodeproj -scheme VerisetBevyXcode \
  -destination 'platform=iOS Simulator,name=iPhone 17' -derivedDataPath build/dd build
xcrun simctl install booted build/dd/Build/Products/Debug-iphonesimulator/VerisetBevyXcode.app
SIMCTL_CHILD_VERISET_SAMPLE_AUTOCLOSE=12 xcrun simctl launch --console-pty booted org.veriset.ads.sample
```

## iOS device

**With the build script:**

```sh
rustup target add aarch64-apple-ios
IOS_SIGN_ID="Apple Development: …" \
IOS_PROFILE="$HOME/Library/Developer/Xcode/UserData/Provisioning Profiles/<profile>.mobileprovision" \
  sample/ios/build.sh device
xcrun devicectl device install app --device <UDID> sample/ios/build/VerisetSample.app
xcrun devicectl device process launch --console --device <UDID> org.veriset.ads.sample
```

The profile must include the device and cover the `org.veriset.ads.sample` identifier (the team's wildcard development profile is enough). For your own app ID pass `IOS_GAD_APP_ID="ca-app-pub-…~…"`.

**With the Xcode project:**

```sh
brew install xcodegen
cd sample/xcode
./gen-plist.sh && xcodegen generate
xcodebuild -project VerisetSampleXcode.xcodeproj -scheme VerisetSampleXcode \
  -destination 'generic/platform=iOS' -derivedDataPath build/dd \
  CODE_SIGN_STYLE=Automatic DEVELOPMENT_TEAM=<TEAM_ID> build
xcrun devicectl device install app --device <UDID> build/dd/Build/Products/Debug-iphoneos/VerisetSampleXcode.app
```

For your own app ID add the `GAD_APPLICATION_ID="ca-app-pub-…~…"` build setting.

`devicectl` cannot launch the app while the phone is locked ("Locked"); unlock it and try again. The `"OS_ACTIVITY_DT_MODE":"YES"` environment variable also shows the Google SDK's console lines.

## Trying live ad units

| Variable | Effect |
|---|---|
| `VERISET_SAMPLE_UNITS="banner,interstitial,rewarded"` | This platform's live unit IDs. Turns test mode off. |
| `VERISET_SAMPLE_TEST_DEVICES="id1,id2"` | Test device IDs |
| `VERISET_SAMPLE_PROBE=1` | Shows no ads; only loads them and opens Ad Inspector |

> **Warning:** if the phone is not a test device, live ads are served. Do not click your own ads; invalid traffic can get the AdMob account suspended.

Android apps cannot receive environment variables. In debug builds the same keys are read from the app's own file:

```sh
adb shell "run-as org.veriset.ads.sample sh -c 'mkdir -p files; echo VERISET_SAMPLE_UNITS=a,b,c > files/sample.env'"
adb shell "run-as org.veriset.ads.sample rm files/sample.env"   # to remove it
```
