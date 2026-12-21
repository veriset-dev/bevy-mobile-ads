# Troubleshooting

**English** · [Türkçe](tr/sorun-giderme.md)

## The app crashes on launch

| Platform | Symptom | Cause and fix |
|---|---|---|
| Android | `IllegalStateException`: "The Google Mobile Ads SDK was initialized incorrectly" | `com.google.android.gms.ads.APPLICATION_ID` is missing from the manifest. [Android setup, step 2](setup-android.md#2-put-the-admob-app-id-in-the-manifest). |
| Android (release) | `Failed to create an instance of androidx.work.impl.WorkDatabase` | R8 full mode removed the Room database class. The module's `consumer-rules.pro` prevents this; make sure the module is added with `implementation(project(...))`. |
| iOS | `GADInvalidInitializationException` | `GADApplicationIdentifier` is missing or empty in `Info.plist`. If you use XcodeGen, its `info:` section may have rewritten the plist. [iOS setup](setup-ios.md#project-with-xcodegen). |
| iOS 27 | The app closes immediately | `UIApplicationSceneManifest` is missing. [iOS setup, Info.plist](setup-ios.md#3-infoplist). |
| iOS 27, Bevy | The app closes immediately even though the scene manifest is present; the console says "UIScene lifecycle" | winit 0.30 does not adopt `UIScene`. [iOS setup, With the Bevy plugin](setup-ios.md#with-the-bevy-plugin), step 3. |

## iOS link error: `veriset_ads_ios_*` not found

- The Swift package is not added to the app target (`VerisetAds` product).
- The Rust library was built as a `cdylib`. Only `staticlib` is supported on iOS.
- The `-ObjC` linker flag is missing.

## "Not a valid bundle" when installing on a device

`CFBundleExecutable` in `Info.plist` does not match the name of the executable Xcode produced. Use `$(EXECUTABLE_NAME)` and `$(PRODUCT_BUNDLE_IDENTIFIER)` instead of fixed names.

## No ads: `No ad to show` / `No fill`

This error is normal for newly created ad units.

1. **Try test mode.** Test units always fill in debug builds. If test units work, the bridge and the setup are correct.
2. **Make the device a test device.** To try live units during development, use `.with_test_devices([...])` or add the device under **Settings › Test devices** in AdMob. On iOS the console asks for the device's advertising ID (IDFA); that requires the app to obtain ATT permission, and the SDK does not always print the ID.
3. **Wait.** New apps and units can take hours to start serving ads.
4. **App status.** Apps not published in a store and not linked to a store listing in AdMob may have "Limited ad serving".

Slots with `.auto_reload()` retry failed loads on their own at 2–64 second intervals.

## The banner is not visible

- **Android, NativeActivity:** banners need GameActivity. [Android setup, step 3](setup-android.md#3-use-gameactivity).
- `show("menu")` was never called, or the banner was hidden with `hide`: check `is_banner_visible`.
- The banner is drawn as a native view on top of the game, so it never ends up behind the game's UI. If the banner covers the game's buttons, move the game's UI up by `banner_height`.
- **iOS, Bevy, `FailedToLoad` with "Ad size will not fit on screen":** the game window is not full screen. [iOS setup, With the Bevy plugin](setup-ios.md#with-the-bevy-plugin), step 2.

## Consent form returns error 3 or 4

If no GDPR message is published for the app in AdMob, UMP returns a "no form configured" error (code 3 on Android, code 4 on iOS). `ConsentInfo.can_request_ads` is still true in this case and ads work; but before releasing in the EU and the UK, create a GDPR message under **Privacy & messaging**.

To try the consent form outside the EU:

```rust
use bevy_mobile_ads::prelude::*;
use bevy_mobile_ads::DebugGeography;

let plugin = AdsPlugin::new([/* slots */])
    .with_debug_geography(DebugGeography::Eea)
    .with_test_devices(["<device id>"]);
```

## Ad Inspector does not open

Ad Inspector only opens on a test device; if it cannot open, the `AdInspectorClosed` event arrives with an error. It also does not open before the SDK starts (before `Initialized`).

> Note: on iOS, Ad Inspector can open even when no test device is registered in the account. Ad Inspector opening does not prove that the device is a test device.

## A short delay after tapping the rewarded ad button

If the ad was preloaded (`is_ready` is true), the remaining delay of about a second is the Google SDK's own startup time: Android opens a separate screen (Activity) for the ad and then starts the video or web view. It can take longer in debug builds, on the first show and on low-end devices.

## No events arrive

- Is `update()` called every frame? (The Bevy plugin does this itself.)
- A second `AdsCore` may have been created in the process: only the most recent one receives events.
- On Android the bridge class may not have been found; look for error lines starting with `bevy_mobile_ads` in logcat.

## Log lines

| Source | Android (logcat tag) | iOS (console) |
|---|---|---|
| Rust core | Through the `log` crate (with Bevy's `LogPlugin`), prefixed with `bevy_mobile_ads:` | Same |
| Bridge | `VerisetAds` | `VerisetAds …` |
| Google SDK | `Ads` | `<Google>` (on a device with `OS_ACTIVITY_DT_MODE=YES`) |

Messages from the core and the bridges are written in Turkish.
