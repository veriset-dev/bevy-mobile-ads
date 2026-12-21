# Bevy Mobile Ads

**English** · [Türkçe](README.tr.md)

[![crates.io](https://img.shields.io/crates/v/bevy_mobile_ads.svg)](https://crates.io/crates/bevy_mobile_ads) [![docs.rs](https://img.shields.io/docsrs/bevy_mobile_ads)](https://docs.rs/bevy_mobile_ads) [![License](https://img.shields.io/crates/l/bevy_mobile_ads.svg)](#license)

**Google Mobile Ads (AdMob) and User Messaging Platform bridge for Rust and Bevy games on Android and iOS.**

Bevy Mobile Ads connects a game written in Rust directly to Google's **official** ads and consent SDKs. There is no third-party ad layer in between: Google's Java SDK runs on Android and Google's Swift package runs on iOS. The Rust side is a thin bridge plus a game-friendly state machine.

[Quick start](#quick-start) · [Documentation](#documentation) · [Sample app](docs/sample-app.md) · [Verification status](docs/verification.md) · [License](#license)

> Developed by VERISET at [veriset.org](https://veriset.org). Not affiliated with Google LLC; Google, AdMob and Google Mobile Ads are trademarks of Google LLC. Not an official part of the Bevy project; an independent package built for the Bevy community.

---

## Highlights

- **Official SDKs, one API.** Android and iOS are driven by the same Rust calls; platform differences stay inside the bridges.
- **Consent first.** The UMP consent form runs before the Ads SDK starts, and no ad request is sent without consent. If the device is offline on first launch, consent is retried automatically.
- **Slot model.** The game gives each ad placement a name (`"reward"`, `"level_end"`); preloading, reloading after a show, and retry with exponential backoff are per-slot settings.
- **Bevy 0.20 plugin.** `AdsPlugin`, the `AdsCtl` system parameter, `AdEvent` messages and the `fullscreen_ad_showing` run condition that pauses the game during full-screen ads.
- **Engine-agnostic core.** `AdsCore` works without Bevy via `default-features = false`.
- **Mock backend on desktop.** The game runs without a phone; fill, consent and rewards are configurable in unit tests.
- **Safe defaults.** In debug builds every slot automatically uses Google's test ad unit, so developers never accidentally click their own live ads.
- **Family-ready.** Age treatment (child/teen), maximum ad content rating, COPPA and TFUA tags.
- **Server-side reward verification.** The client passes SSV identifiers; the `ssv` feature of the same crate verifies Google's signed callback on your server.

## Supported ad formats

| Format | Slot constructor | Notes |
|---|---|---|
| Banner | `AdSlot::banner` | Adaptive (default), 320×50, 300×250, 320×100; top or bottom |
| Interstitial | `AdSlot::interstitial` | Full screen |
| Rewarded | `AdSlot::rewarded` | `RewardEarned` event, SSV support |
| Rewarded interstitial | `AdSlot::rewarded_interstitial` | Full screen, rewarded |
| App open | `AdSlot::app_open` | Shown when the game requests it |

Also included: UMP consent and privacy options forms, iOS App Tracking Transparency (ATT), paid events (`Paid`), ad audio mute and volume, Ad Inspector and the ad debug menu.

## Requirements

| Component | Version |
|---|---|
| Rust | Edition 2024; Rust 1.97.1+ with the `bevy` feature (Bevy 0.20's minimum) |
| Bevy | 0.20 (optional) |
| Android | API 24 (Android 7.0) or later, Gradle-packaged app, GameActivity recommended |
| iOS | iOS 13 or later, Xcode, Swift Package Manager |
| Google Mobile Ads SDK | Android 25.6.0, iOS 13.13.0 |
| User Messaging Platform | Android 4.0.0, iOS 3.1.0 |

SDK versions are pinned in `android/build.gradle.kts` and `ios/Package.swift`. Upgrade steps: [docs/architecture.md](docs/architecture.md#upgrading-the-sdks).

## Quick start

**1. Add the crate** from [crates.io](https://crates.io/crates/bevy_mobile_ads)

```sh
cargo add bevy_mobile_ads
```

or in `Cargo.toml`:

```toml
[dependencies]
bevy_mobile_ads = "0.1"
```

**2. Define slots and listen for events**

```rust,no_run
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

const REWARD: &str = "reward";

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(
            AdsPlugin::new([
                AdSlot::rewarded(REWARD, AdUnit::new("ca-app-pub-XXXXXXXXXXXXXXXX/1111111111", "ca-app-pub-XXXXXXXXXXXXXXXX/2222222222"))
                    .preload()
                    .auto_reload(),
                AdSlot::interstitial("level_end", AdUnit::new("ca-app-pub-XXXXXXXXXXXXXXXX/3333333333", "ca-app-pub-XXXXXXXXXXXXXXXX/4444444444"))
                    .preload()
                    .auto_reload(),
                AdSlot::banner("menu", AdUnit::new("ca-app-pub-XXXXXXXXXXXXXXXX/5555555555", "ca-app-pub-XXXXXXXXXXXXXXXX/6666666666"), BannerPosition::Bottom),
            ])
            .with_max_ad_content_rating(ContentRating::ParentalGuidance),
        )
        .add_systems(Update, (grant_reward, gameplay.run_if(not(fullscreen_ad_showing))))
        .run();
}

/// Call from your "Watch ad" button; show the button only while `ads.is_ready(REWARD)`.
fn watch_ad(mut ads: AdsCtl) {
    ads.show(REWARD);
}

fn grant_reward(mut events: MessageReader<AdEvent>) {
    for event in events.read() {
        if let AdEvent::RewardEarned { slot, reward } = event {
            if slot == REWARD {
                // Grant reward.amount to the player (reward.kind: the reward name set on the AdMob unit).
            }
        }
    }
}

fn gameplay() {
    // Does not run while a full-screen ad is showing.
}
```

In debug builds, Google's test units are used instead of the IDs above. In release builds pass `.with_test_mode(false)`.

**3. Set up the platforms**

- Android: add the Gradle module and put your AdMob app ID in the manifest → [docs/setup-android.md](docs/setup-android.md)
- iOS: add the Swift package, the `-ObjC` linker flag and the `Info.plist` keys → [docs/setup-ios.md](docs/setup-ios.md)

## Documentation

| Document | Contents |
|---|---|
| [Usage guide](docs/usage.md) | Slots, requests, state, events, consent, banner layout, age and content settings, audio, debugging tools, engine-agnostic use, testing |
| [Android setup](docs/setup-android.md) | Gradle module, manifest, GameActivity, R8 |
| [iOS setup](docs/setup-ios.md) | Swift package, staticlib linking, `Info.plist`, ATT, Xcode project |
| [Reward verification (SSV)](docs/reward-verification.md) | Client identifiers, server-side signature verification, replay protection |
| [Architecture](docs/architecture.md) | Core, backends, threading, event codes, SDK upgrades |
| [Sample app](docs/sample-app.md) | Building and running the sample on Android, the iOS simulator and devices |
| [Troubleshooting](docs/troubleshooting.md) | Startup crashes, empty ads, missing banners, consent form errors |
| [Release checklist](docs/release-checklist.md) | What to do before shipping to the stores |
| [Verification status](docs/verification.md) | What was verified, where and how |

Turkish documentation: [docs/tr/](docs/tr/kullanim.md).

## How it works

```text
 Game (Bevy systems or your own loop)
   │  AdsCtl / AdsCore: load · show · hide · …          ▲ AdEvent
   ▼                                                    │
 AdsCore ── slot state · consent gate · reloading · event queue
   │
   ├── Android ── JNI ──────► org.veriset.ads.VerisetAds (Java)   ─► Google Mobile Ads + UMP
   ├── iOS ────── C ABI ────► VerisetAds Swift package (Obj-C)    ─► Google Mobile Ads + UMP
   └── Desktop ──────────────► mock backend (instant replies, for tests)
```

All SDK calls run on the platform's main thread. SDK callbacks are written to a single channel, and the game drains it each frame with `update()` on its own thread. Details: [docs/architecture.md](docs/architecture.md).

## Repository layout

```text
├── src/                 Rust crate: core, configuration, events, Bevy plugin, SSV verifier
│   └── backend/         Android (JNI), iOS (C ABI) and desktop mock backends
├── android/             Android bridge: Gradle library module (Java) and R8 rules
├── ios/                 iOS bridge: Swift package (Objective-C)
├── sample/              Sample apps: Rust flow, Bevy app, Android, iOS and Xcode shells, iOS UI test
└── docs/                Documentation (English; Turkish in docs/tr) and screenshots
```

## Testing

```sh
cargo test --features ssv                     # desktop: core, mock backend, SSV, documentation examples
cargo check --target aarch64-apple-ios        # iOS compile check
. sample/ndk-env.sh && cargo check --target aarch64-linux-android --features bevy/android-game-activity
```

The full on-device verification list, including what has not been tried yet: [docs/verification.md](docs/verification.md).

## Out of scope

Not in this release: native ads, mediation adapters, Ad Manager formats, automatic app open ads on foreground, web and desktop ads.

## Contributing

Bug reports and pull requests are welcome. Before submitting a change:

1. `cargo test --features ssv` and `cargo check` for both platforms must pass.
2. Changes to the bridges must be tried with the sample app on at least one device, and [docs/verification.md](docs/verification.md) updated.
3. If event or format numbers change, update the Rust, Java and Objective-C sides together ([docs/architecture.md](docs/architecture.md#event-codes)).
4. Keep the English and Turkish documentation in sync.

Contributions are accepted under the dual license below.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The Google Mobile Ads and User Messaging Platform SDKs are not included in this repository; they are downloaded at build time under Google's own terms.

---

Copyright © 2026 VERISET A.Ş.
