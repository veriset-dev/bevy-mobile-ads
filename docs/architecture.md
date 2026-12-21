# Architecture

**English** · [Türkçe](tr/mimari.md)

## Layers

| Layer | Location | Responsibility |
|---|---|---|
| Configuration and types | `src/config.rs`, `src/event.rs` | `AdSlot`, `AdUnit`, `AdsConfig`, `AdEvent` and state types |
| Core | `src/core.rs` | Slot state machine, consent gate, queued requests, reloading and backoff, stored audio settings |
| Backend interface | `src/backend/mod.rs` | `Backend` trait, raw event channel, event codes |
| Android backend | `src/backend/android.rs` | JNI: calls the `org.veriset.ads.VerisetAds` Java class |
| iOS backend | `src/backend/ios.rs` | C ABI: calls the `veriset_ads_ios_*` functions |
| Mock backend | `src/backend/mock.rs` | Desktop and tests: replies to every request immediately |
| Bevy plugin | `src/plugin.rs` | `Ads` resource, `AdsCtl`, `AdEvent` messages, `fullscreen_ad_showing` |
| SSV verifier | `src/ssv.rs` | Signature verification of the server-side reward callback (`ssv` feature) |
| Android bridge | `android/` | Java: Google Mobile Ads and UMP calls, banner layout, lifecycle |
| iOS bridge | `ios/` | Objective-C: Google Mobile Ads and UMP calls, banner layout, ATT |

## Data flow

```text
 game ──request──► AdsCore ──Backend──► bridge (Java / Obj-C) ──► Google SDK
                     ▲                                               │
                     │                    SDK callback                │
 game ◄─AdEvent── update() ◄── channel ◄── emit(Raw) ◄───────────────┘
```

1. The game sends a request (`load`, `show`, …). The core updates the slot state and forwards it to the backend; before the SDK starts, it queues the request.
2. The bridge moves the request to the platform's main thread and calls the SDK.
3. SDK callbacks become raw events (`Raw`) in the bridge and are written to a single process-wide channel.
4. The game calls `update()` every frame (in Bevy the plugin does this in the `First` schedule). The core drains the channel, updates state, runs timers and returns a list of `AdEvent`s to the game.

Consequences of this design:

- Game code never runs on an SDK callback thread.
- Events arrive in the game's own frame order; there are no locks or concurrency to think about.
- There must be a single `AdsCore` per process: a new core takes over the channel and the old one stops receiving events.

## Slot states

```text
 Empty ──load──► Loading ──Loaded──► Ready ──show──► Showing ──Dismissed──► Empty
                    │                                   │                     │
                    └─FailedToLoad─► Failed             └─FailedToShow─► Empty │
                                       │                                      │
                  auto_reload: retry after 2…64 s ◄────────────── auto_reload ┘
```

Banners do not enter the `Showing` state; their visibility is tracked separately (`is_banner_visible`).

## Consent gate

`start()` calls the bridge's `init`: UMP consent information is updated, the form is shown if needed, ATT is optionally requested on iOS, and the SDK is started if ads can be requested. All loads are queued until the `Initialized` event arrives. If consent information cannot be fetched (offline first launch), `init` is retried at growing intervals.

## Event codes

Rust, Java and Objective-C share the same numeric codes. When a code is added or changed, update all three together: `src/backend/mod.rs` (`kind`), `android/src/main/java/org/veriset/ads/VerisetAds.java`, `ios/Sources/VerisetAds/VerisetAds.m`.

| Code | Event |
|---|---|
| 0 | `CONSENT` |
| 1 | `INITIALIZED` |
| 2 | `LOADED` |
| 3 | `FAILED_LOAD` |
| 4 | `SHOWN` |
| 5 | `FAILED_SHOW` |
| 6 | `IMPRESSION` |
| 7 | `CLICKED` |
| 8 | `DISMISSED` |
| 9 | `REWARD` |
| 10 | `PAID` |
| 11 | `PRIVACY_CLOSED` |
| 12 | `INSPECTOR_CLOSED` |

The numbers of the format (`AdFormat`), banner position (`BannerPosition`), banner size (`BannerSize`), age treatment (`AgeTreatment`) and debug geography (`DebugGeography`) are also shared with the bridges; do not change the values in `src/config.rs`.

## Platform selection

| Target | Backend |
|---|---|
| `target_os = "android"` | Android (JNI). If the Java class is missing, ads stay disabled and loads return errors. |
| `target_os = "ios"` | iOS (C ABI). Symbols come from the Swift package at the app's final link. |
| Anything else | Mock backend |

## Cargo features

| Feature | Default | Description |
|---|---|---|
| `bevy` | On | Bevy 0.20 plugin |
| `ssv` | Off | Server-side reward verifier (pulls in `p256`, `base64`, `serde_json`) |

## Upgrading the SDKs

1. Android: change the `play-services-ads` and `user-messaging-platform` versions in `android/build.gradle.kts`.
2. iOS: change the package versions in `ios/Package.swift`; refresh `ios/Package.resolved` with Xcode or `swift package resolve`.
3. Fix APIs that Google's release notes mark as removed or renamed in the bridges.
4. Run the sample app on both platforms and update the [verification table](verification.md).
5. Update the [requirements](../README.md#requirements) table in the README.
