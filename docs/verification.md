# Verification status

**English** · [Türkçe](tr/dogrulama.md)

This page shows where and how each feature was verified. Last updated: 2026-12-21, version 0.1.

**Legend:** ✅ verified by running · — no equivalent on the platform

## Environments

| Platform | Environment |
|---|---|
| Android | API 34, GameActivity; debug and R8-shrunk release builds |
| iOS simulator | iPhone 17 and iPhone 17e, iOS 27 |
| iOS device | iPhone 11, iOS 26; both the build-script path and the Xcode project + local Swift package path |

Unless noted otherwise, ads came from Google's public test units. Flows that need taps on iOS run as an XCUITest ([Sample app](sample-app.md#ios-ui-test)).

## Results

| Feature | Android | iOS |
|---|---|---|
| Consent (UMP) → SDK start | ✅ | ✅ simulator and device |
| EEA consent form shown and answered | ✅ | ✅ simulator |
| Banner (bottom, adaptive, above the safe area edge) | ✅ | ✅ simulator and device |
| Banner height reaches the game | ✅ 128 dp | ✅ 122–126 pt (simulator), 129 pt (device) |
| Touches pass to the game while a banner is visible | ✅ | ✅ simulator |
| Interstitial, close and `Dismissed` | ✅ | ✅ simulator and device |
| Rewarded ad, `RewardEarned` and close | ✅ | ✅ simulator and device |
| Rewarded interstitial, `RewardEarned` and close | ✅ | ✅ simulator |
| App open ad, close and `Dismissed` | ✅ | ✅ simulator |
| Privacy options form, `PrivacyOptionsClosed` | ✅ | ✅ simulator |
| App Tracking Transparency (ATT) | — | ✅ simulator: prompt shown after the consent form; "Allow" read back as `att=3` |
| Age treatment and content rating reach the SDK | ✅ read back: `yaş=TEEN derece=G` | ✅ read back on device: `yaş=2 derece=G` |
| Legacy TFCD/TFUA tags are not sent together with age treatment | ✅ `tfcd=-1 tfua=-1` | ✅ `tfcd=(null) tfua=(null)` |
| Ad mute and volume | ✅ | ✅ |
| Ad Inspector opens and closes, event arrives | ✅ | ✅ simulator and device |
| Ad debug menu | ✅ | ✅ simulator and device |
| Consent reset: the next launch shows the consent form again | ✅ | ✅ simulator |
| SSV identifier is passed to the rewarded ad | ✅ | ✅ |
| SSV server verification (`ssv`) | ✅ unit tests: a callback signed in Google's format, rejection of a tampered callback, Google's real key file | ✅ same |
| Banner pauses in the background and under full-screen ads | ✅ | — no SDK API |
| Activity recreated in the same process | ✅ ads on the new Activity | — |
| R8-shrunk release build | ✅ with the module's rules | — |
| Live AdMob app and units | ✅ requests marked as coming from a test device; ads labelled "Test Ad", the unit's reward setting arrived in the event, full flow passed | ✅ simulator: ads labelled "Test mode", the unit's reward setting arrived in the event, full flow passed |
| Bevy `AdsPlugin` (`sample/bevy`): banner, interstitial, rewarded ad, `RewardEarned` | ✅ | ✅ simulator (iOS 27) |

The `yaş`/`derece` values are the bridges' Turkish log output: age treatment and maximum content rating.

## Screenshots

| | Android | iOS |
|---|---|---|
| Banner | [android_afis.jpg](screenshots/android_afis.jpg) | [ios_afis.jpg](screenshots/ios_afis.jpg) |
| Interstitial | [android_gecis.jpg](screenshots/android_gecis.jpg) | [ios_gecis.jpg](screenshots/ios_gecis.jpg) |
| Rewarded | [android_odullu.jpg](screenshots/android_odullu.jpg) | [ios_odullu.jpg](screenshots/ios_odullu.jpg) |
| Rewarded interstitial | [android_odullu_gecis.jpg](screenshots/android_odullu_gecis.jpg) | [ios_odullu_gecis.jpg](screenshots/ios_odullu_gecis.jpg) |
| App open | [android_acilis.jpg](screenshots/android_acilis.jpg) | [ios_acilis.jpg](screenshots/ios_acilis.jpg) |
| Privacy options form | [android_gizlilik_secenekleri.jpg](screenshots/android_gizlilik_secenekleri.jpg) | [ios_gizlilik_secenekleri.jpg](screenshots/ios_gizlilik_secenekleri.jpg) |
| ATT | — | [ios_takip_izni.jpg](screenshots/ios_takip_izni.jpg) |
| Ad Inspector | [android_ad_inspector.jpg](screenshots/android_ad_inspector.jpg) | [ios_ad_inspector.jpg](screenshots/ios_ad_inspector.jpg) |
| Ad debug menu | [android_hata_ayiklama_menusu.jpg](screenshots/android_hata_ayiklama_menusu.jpg) | [ios_hata_ayiklama_menusu.jpg](screenshots/ios_hata_ayiklama_menusu.jpg) |
| Bevy sample | [android_bevy_gecis.jpg](screenshots/android_bevy_gecis.jpg) | [ios_bevy_odullu.jpg](screenshots/ios_bevy_odullu.jpg) |
| R8 build, Activity recreation | [android_r8_yeniden_acilis_afis.jpg](screenshots/android_r8_yeniden_acilis_afis.jpg) | — |

## Automated checks

```sh
cargo test --features ssv
cargo check --target aarch64-apple-ios
. sample/ndk-env.sh && cargo check --target aarch64-linux-android --features bevy/android-game-activity
```

The desktop tests cover the consent gate, the rewarded ad cycle, retry when there is no fill, banner show/hide, deferred audio settings, SSV verification and the Rust examples in the README and the documentation.
