# iOS setup

**English** · [Türkçe](tr/kurulum-ios.md)

The iOS bridge is a Swift package in the `ios/` folder (written in Objective-C). It pulls in the Google Mobile Ads and UMP packages through Swift Package Manager. The Rust side calls the bridge's C functions through the C ABI.

## Requirements

- Xcode and an iOS 13 or later deployment target
- Rust targets: `aarch64-apple-ios` (device), `aarch64-apple-ios-sim` (Apple Silicon simulator)
- The Rust game must be built as a **`staticlib`**

## 1. Add the Swift package

In Xcode choose **File › Add Package Dependencies… › Add Local…**, select this repository's `ios/` folder and add the **`VerisetAds`** product to your app target. Xcode downloads the Google Mobile Ads and User Messaging Platform packages itself.

The package links the `AppTrackingTransparency` framework on its own.

## 2. Linker settings

- Add `-ObjC` to the target's **Other Linker Flags**. The Google SDK's Objective-C categories are not loaded without it.
- Link the Rust library **only as a `staticlib`**. A `cdylib` cannot be linked for iOS, because the bridge symbols (`veriset_ads_ios_*`) come from the Swift package at the app's final link.

```toml
# The game's Cargo.toml
[lib]
crate-type = ["staticlib"]
```

Build the Rust library in a **Run Script** pre-build phase, place it in a folder listed in `LIBRARY_SEARCH_PATHS`, and add `-l<library_name>` to `OTHER_LDFLAGS`. A ready-made example: `sample/xcode/build-rust.sh` and `sample/xcode/project.yml`.

The `SDKROOT` and `LIBRARY_PATH` variables from Xcode's environment can point Rust build scripts at the wrong SDK. The sample script runs cargo without them:

```sh
env -u SDKROOT -u LIBRARY_PATH cargo rustc --release --lib --crate-type staticlib --target aarch64-apple-ios
```

## 3. Info.plist

| Key | Required | Description |
|---|---|---|
| `GADApplicationIdentifier` | Yes | The AdMob **app** ID (`ca-app-pub-…~…`). Without it the SDK crashes on launch with `GADInvalidInitializationException`. Test: `ca-app-pub-3940256099942544~1458002511` |
| `SKAdNetworkItems` | Yes (release) | Google's full SKAdNetwork list: [Google Mobile Ads iOS quick start](https://developers.google.com/admob/ios/quick-start). The SDK logs missing entries to the console. |
| `NSUserTrackingUsageDescription` | Optional | If present, App Tracking Transparency (ATT) is requested once after the consent form; otherwise it is not. |
| `UIApplicationSceneManifest` | Yes (iOS 27) | iOS 27 terminates apps that do not declare a scene lifecycle at launch. For Bevy, see [With the Bevy plugin](#with-the-bevy-plugin). |

To switch between the live and the test ID with a build setting, use a variable in `Info.plist`:

```xml
<key>GADApplicationIdentifier</key><string>$(GAD_APPLICATION_ID)</string>
```

```sh
xcodebuild … GAD_APPLICATION_ID="ca-app-pub-…~…" build
```

## With the Bevy plugin

`AdsPlugin` uses the bridge directly; the game needs three things that every Bevy iOS app needs. `sample/bevy/` and `sample/xcode/bevy-main.m` are a complete, working example (Xcode scheme `VerisetBevyXcode`).

1. **Entry point.** `#[bevy_main]` only generates the Android entry point. Export one for iOS and call it from a small `main` in Objective-C:

   ```rust,ignore
   #[cfg(target_os = "ios")]
   #[unsafe(no_mangle)]
   pub extern "C" fn main_rs() {
       main();
   }
   ```

2. **Full-screen window.** Bevy's default window is 1280×720; on iOS winit then makes the game view larger than the screen and the adaptive banner fails with "Ad size will not fit on screen". Use a full-screen window mode:

   ```rust,ignore
   DefaultPlugins.set(WindowPlugin {
       primary_window: Some(Window { mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary), ..default() }),
       ..default()
   })
   ```

3. **Scene lifecycle (iOS 27).** winit 0.30, which Bevy 0.20 uses, does not adopt `UIScene`, and iOS 27 refuses to launch such an app. `sample/xcode/bevy-main.m` defines a scene delegate, `BevyScene`, and moves winit's window into that scene when it becomes visible (about 35 lines). Copy it into your game's Xcode project and set `UISceneDelegateClassName` to `BevyScene` in the `UIApplicationSceneManifest` of your `Info.plist`.

## How the bridge works

- Rust calls the `veriset_ads_ios_*` functions declared in `include/VerisetAds.h`; the bridge calls back into Rust's `veriset_ads_on_event` for every event.
- All SDK calls are dispatched to the main queue (`dispatch_get_main_queue`).
- Banners are added to the root view controller of the app's main window and pinned to the safe area.

## Project with XcodeGen

The `sample/xcode/` folder generates the Xcode project with XcodeGen; it follows the same path a real game would (Xcode project + local Swift package + Rust staticlib):

```sh
brew install xcodegen
cd sample/xcode
./gen-plist.sh            # builds an Info.plist with build variables from ../ios/Info.plist
xcodegen generate
```

Do not use XcodeGen's `info:` section: it rewrites `Info.plist` and removes `GADApplicationIdentifier`. That is why the sample generates the plist with a separate script.

## Signing

An Xcode-managed development profile is rejected for manual signing. Use automatic signing when building from the command line:

```sh
xcodebuild … CODE_SIGN_STYLE=Automatic DEVELOPMENT_TEAM=<TEAM_ID> build
```

## Checking

In debug builds (`DEBUG=1`) the bridge logs the age and content settings sent to the SDK:

```text
VerisetAds istek ayarı: yaş=2 derece=G tfcd=(null) tfua=(null)
```

The log line is in Turkish: `yaş` is the age treatment and `derece` is the maximum content rating.

To see the console on a device:

```sh
xcrun devicectl device process launch --console --device <UDID> <bundle-id>
```
