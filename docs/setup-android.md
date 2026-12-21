# Android setup

**English** · [Türkçe](tr/kurulum-android.md)

The Android bridge is a Gradle library module in the `android/` folder. It is written in Java, so the game project does not need the Kotlin plugin. The Rust side connects to the bridge through JNI.

## Requirements

- An Android app packaged with Gradle (like Bevy's `examples/mobile/android_example` layout)
- `minSdk` 24 (Android 7.0) or later, `compileSdk` 36
- JDK 17
- **GameActivity** (recommended; see below)

## 1. Add the module to Gradle

`settings.gradle.kts`:

```kotlin
include(":bevy-mobile-ads")
project(":bevy-mobile-ads").projectDir = file("../bevy-mobile-ads/android") // this repository's android/ folder
```

The app module's `build.gradle.kts`:

```kotlin
dependencies {
    implementation(project(":bevy-mobile-ads"))
}
```

The module brings Google Mobile Ads (`play-services-ads`) and UMP (`user-messaging-platform`) as `api` dependencies; you do not need to add them yourself.

## 2. Put the AdMob app ID in the manifest

`AndroidManifest.xml`, inside `<application>`:

```xml
<meta-data
    android:name="com.google.android.gms.ads.APPLICATION_ID"
    android:value="ca-app-pub-XXXXXXXXXXXXXXXX~YYYYYYYYYY" />
```

This is the **app** ID (it contains `~`), not an ad unit ID. Without it the app crashes on launch.

Google's test app ID for development: `ca-app-pub-3940256099942544~3347511713`.

To switch between the live and the test ID per build, use a placeholder:

```kotlin
// app/build.gradle.kts, inside defaultConfig
manifestPlaceholders["gadAppId"] = (project.findProperty("gadAppId") as String?) ?: "ca-app-pub-3940256099942544~3347511713"
```

```xml
<meta-data android:name="com.google.android.gms.ads.APPLICATION_ID" android:value="${gadAppId}" />
```

Build: `gradle -PgadAppId=ca-app-pub-…~… :app:assembleRelease`.

## 3. Use GameActivity

All formats work with GameActivity (`androidx.games:games-activity`), Bevy's default. Enable Bevy's `android-game-activity` feature on the Rust side.

With NativeActivity, full-screen ads work but **banners are not visible**, because native code draws the whole window and there is no View hierarchy.

## 4. Release builds (R8)

The module ships its own R8 rules (`android/consumer-rules.pro`). They:

- keep the bridge class and methods that Rust calls through JNI from being shrunk;
- stop the old Room and WorkManager versions pulled in by the Google SDK from crashing in R8 full mode.

Use Android's optimized rule file in release builds as well:

```kotlin
buildTypes {
    release {
        isMinifyEnabled = true
        proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
    }
}
```

## With the Bevy plugin

`AdsPlugin` takes the Activity from Bevy's `ANDROID_APP` itself; no extra step is needed. Enable Bevy's `android-game-activity` feature and mark your entry point with `#[bevy_main]`; `sample/bevy/` is a complete example (`BEVY=1 sample/android/build.sh`).

While a full-screen ad is in front, Android pauses the game's Activity and Bevy stops updating. The events of that ad (`Shown`, `RewardEarned`, …) are delivered together, in order, on the first frame after the game returns.

## Activity without the Bevy plugin

When using `AdsCore` without the Bevy plugin, pass the Activity **before** calling `AdsCore::new`:

```rust,ignore
// android-activity AndroidApp
bevy_mobile_ads::android::set_activity(app.vm_as_ptr(), app.activity_as_ptr());
```

This call is required: android-activity 0.6 puts the Application, not the Activity, into `ndk-context`, and ads cannot be shown without an Activity.

## How the bridge works

- Rust finds the `org.veriset.ads.VerisetAds` class through the Activity's class loader. This is needed because native threads only see the system class loader.
- The callback method (`nativeOnEvent`) is registered at runtime, so the bridge works the same with GameActivity and NativeActivity.
- All SDK calls are moved to the UI thread on the Java side.
- When the Activity is recreated, ads attach to the new Activity; banners are released when the Activity is destroyed.

If the bridge class cannot be found (the module was not added), ads stay disabled, every load returns `FailedToLoad`, and the error is written to logcat.

## Checking

```sh
adb logcat -s Ads VerisetAds
```

On the first request, the Google SDK writes to logcat whether the device is a test device, along with its test device ID.
