# Usage guide

**English** · [Türkçe](tr/kullanim.md)

This page covers using Bevy Mobile Ads inside a game. For platform setup see the [Android](setup-android.md) and [iOS](setup-ios.md) pages.

- [Core concepts](#core-concepts)
- [Defining slots](#defining-slots)
- [Plugin settings](#plugin-settings)
- [Requests](#requests)
- [Reading state](#reading-state)
- [Events](#events)
- [Consent (UMP)](#consent-ump)
- [Banner layout](#banner-layout)
- [Age and content settings](#age-and-content-settings)
- [Ad audio](#ad-audio)
- [Test mode and test devices](#test-mode-and-test-devices)
- [Debugging tools](#debugging-tools)
- [Engine-agnostic use](#engine-agnostic-use)
- [Unit testing](#unit-testing)

## Core concepts

| Concept | Description |
|---|---|
| **Slot** (`AdSlot`) | A place where the game shows an ad. The game picks its name; each slot has a format and an ad unit for both platforms. |
| **Ad unit** (`AdUnit`) | The ID of the unit created in AdMob (`ca-app-pub-…/…`), separate for Android and iOS. |
| **Core** (`AdsCore`) | The engine-agnostic object that manages slot state, the consent gate and reloading. |
| **Plugin** (`AdsPlugin`) | Puts the core into a Bevy resource (`Ads`) and emits events as `AdEvent` messages at the start of every frame. |

The flow is always the same: **consent → SDK start → load → show → events**. The game only sends requests and reads events; the core handles the ordering.

## Defining slots

```rust
use bevy_mobile_ads::prelude::*;

let slots = [
    // Rewarded: loads as soon as the SDK is ready and reloads after every show.
    AdSlot::rewarded("reward", AdUnit::new("ca-app-pub-…/android", "ca-app-pub-…/ios")).preload().auto_reload(),
    // Interstitial: at the end of a level.
    AdSlot::interstitial("level_end", AdUnit::new("ca-app-pub-…/android", "ca-app-pub-…/ios")).preload().auto_reload(),
    // Banner: below the menu, standard 320×50 size.
    AdSlot::banner("menu", AdUnit::new("ca-app-pub-…/android", "ca-app-pub-…/ios"), BannerPosition::Bottom).size(BannerSize::Standard),
];
```

| Constructor | Format |
|---|---|
| `AdSlot::banner(name, unit, position)` | Banner. Position is `Top` or `Bottom`. |
| `AdSlot::interstitial(name, unit)` | Interstitial |
| `AdSlot::rewarded(name, unit)` | Rewarded |
| `AdSlot::rewarded_interstitial(name, unit)` | Rewarded interstitial |
| `AdSlot::app_open(name, unit)` | App open |

| Modifier | Effect |
|---|---|
| `.preload()` | Load as soon as the SDK starts. |
| `.auto_reload()` | Load the next ad after a full-screen ad closes. On a failed load, retry after 2, 4, 8 … 64 seconds. |
| `.size(BannerSize)` | Banner size: `Adaptive` (default, Google's recommended anchored adaptive banner), `Standard` (320×50), `MediumRectangle` (300×250), `Large` (320×100). |

Full-screen ads are single-use: a shown ad cannot be shown again. Without `.auto_reload()`, call `load` or `show` before the next show.

## Plugin settings

```rust
use bevy_mobile_ads::prelude::*;

let plugin = AdsPlugin::new([/* slots */])
    .with_test_mode(false)                          // release build: live units
    .with_test_devices(["<test device id>"])        // the team's phones
    .with_age_treatment(AgeTreatment::Child)
    .with_max_ad_content_rating(ContentRating::General);
```

| Method | Default | Description |
|---|---|---|
| `with_test_mode(bool)` | `true` in debug builds | When on, every slot uses Google's public test unit. |
| `with_test_devices(ids)` | Empty | Devices that receive test ads from live units. On Android the SDK prints the ID to logcat on the first request; on iOS it may not, and the ID is the device's advertising ID (IDFA, requires ATT permission). |
| `with_debug_geography(DebugGeography)` | `Disabled` | Try the consent form outside the EU (`Eea`, `NotEea`, `RegulatedUsState`, `Other`). Only effective on test devices. |
| `with_age_treatment(AgeTreatment)` | Not sent | `Child` or `Teen`. Google's new age setting. |
| `with_max_ad_content_rating(ContentRating)` | Google default | `General` (G), `ParentalGuidance` (PG), `Teen` (T), `MatureAudience` (MA). |
| `with_under_age_of_consent(bool)` | `false` | Under the age of consent (TFUA). |
| `with_child_directed(bool)` | Not sent | Legacy TFCD tag; deprecated in favor of `with_age_treatment(AgeTreatment::Child)`. |

`DebugGeography` is not in the `prelude`; import it with `use bevy_mobile_ads::DebugGeography;`. Every setting is also a field of `AdsConfig`; `AdsPlugin::from_config(cfg)` takes a ready-made configuration.

## Requests

In Bevy, requests go through the `AdsCtl` system parameter:

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn offer_continue(mut ads: AdsCtl) {
    if ads.is_ready("reward") {
        ads.show("reward");
    }
}
```

| Request | Behavior |
|---|---|
| `load(name)` | Loads the slot. Does nothing if it is already loaded, loading or showing. Before the SDK starts, the request is queued and sent once it does. |
| `show(name)` | Shows immediately if ready; otherwise loads and shows when loaded. For a banner, makes it visible. |
| `show_if_ready(name) -> bool` | Shows only if ready. Does not show while another full-screen ad is open. Returns `true` if shown. |
| `hide(name)` | Hides a banner; it stays loaded and `show` makes it visible again. No effect on full-screen ads. |
| `show_privacy_options()` | Opens the UMP privacy options form. |

If the load behind a `show` fails, the pending show is cancelled. A late-filling ad therefore never pops up unexpectedly after the player has moved to another screen.

**Tip:** show the rewarded ad button only while `is_ready` is true. The ad then opens immediately when the player taps, with no "loading" wait.

## Reading state

Through `Res<Ads>` (or `AdsCtl`) in Bevy:

| Query | Returns |
|---|---|
| `is_ready(name)` | Whether the slot is ready to show |
| `state(name)` | `SlotState::Empty`, `Loading`, `Ready`, `Showing`, `Failed` |
| `is_banner_visible(name)` | Whether the banner is visible |
| `banner_height(name)` | Height of the visible banner in logical pixels (Android dp, iOS pt); 0 when hidden |
| `is_fullscreen_showing()` | Whether a full-screen ad is open |
| `consent()` | `ConsentInfo`: consent status, whether ads can be requested, whether a privacy button is required |
| `is_initialized()` | Whether the Mobile Ads SDK has started |

A ready-made run condition pauses the game during full-screen ads:

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn gameplay() {}

fn setup(app: &mut App) {
    app.add_systems(Update, gameplay.run_if(not(fullscreen_ad_showing)));
}
```

## Events

`AdEvent` messages are emitted at the start of every frame (the `First` schedule). The `slot` field is the slot name.

| Event | When |
|---|---|
| `ConsentChanged(ConsentInfo)` | Consent status was learned or changed |
| `Initialized` | The Mobile Ads SDK started; queued loads were sent |
| `Loaded { slot }` | An ad loaded |
| `FailedToLoad { slot, error }` | A load failed (`error.code`, `error.message` come from the SDK) |
| `Shown { slot }` | The ad is on screen |
| `FailedToShow { slot, error }` | A show failed |
| `Impression { slot }` | An impression was recorded |
| `Clicked { slot }` | The ad was clicked |
| `Dismissed { slot }` | A full-screen ad closed |
| `RewardEarned { slot, reward }` | The player earned the reward (`reward.kind`, `reward.amount`: the values set on the AdMob unit) |
| `Paid { slot, value }` | Paid event; the value is `value.micros / 1_000_000` in `value.currency` |
| `PrivacyOptionsClosed { error }` | The privacy options form closed |
| `AdInspectorClosed { error }` | Ad Inspector closed; carries an error if it could not open |

> **Important:** the client-side `RewardEarned` event is for UI feedback. Rewards with real value (currency, rankings) must be verified on the server: [Reward verification (SSV)](reward-verification.md).

## Consent (UMP)

The plugin starts Google's consent flow on launch:

1. UMP updates consent information and shows the consent form when required (for example in the EU and the UK).
2. On iOS, if `Info.plist` contains `NSUserTrackingUsageDescription`, the App Tracking Transparency (ATT) prompt is shown after the consent form.
3. Once ads can be requested, the Mobile Ads SDK starts and the `Initialized` event arrives.

No ad request is sent without consent. If the device is offline on first launch, consent information cannot be fetched; the core retries automatically after 16, 32 and then 64 seconds.

**Privacy button:** in the EU and the UK, players must be able to change their consent later. When `ads.consent().privacy_options_required` is true, show a "Privacy options" button in your settings screen that calls `ads.show_privacy_options()`.

The consent form appears once a GDPR message is published under **Privacy & messaging** in AdMob. Without a message UMP returns an error, but ads can still be requested ([troubleshooting](troubleshooting.md#consent-form-returns-error-3-or-4)).

## Banner layout

A bottom banner sits on the bottom edge of the safe area (just above the system bar); a top banner sits on the top edge (just below the status bar). Keep the game's UI out from under the banner:

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn bottom_inset(ads: Res<Ads>) -> f32 {
    ads.banner_height("menu") // + the game's own safe-area inset
}
```

- The default `BannerSize::Adaptive` takes about 120–130 logical pixels on a phone. For a smaller banner use `.size(BannerSize::Standard)` (50 px).
- On Android, banners are paused (`pause`) automatically when the game goes to the background or a full-screen ad opens on top, and resumed (`resume`) on return. The game does not need to do anything. The iOS SDK has no pause API for banners.
- While a banner is visible, touches outside it reach the game.

## Age and content settings

| Game type | Recommended setting |
|---|---|
| Directed at children | `with_age_treatment(AgeTreatment::Child)` and `with_max_ad_content_rating(ContentRating::General)` |
| General audience including teens | `with_age_treatment(AgeTreatment::Teen)` and `ContentRating::ParentalGuidance` |
| Adults | Content rating only |

When `with_age_treatment` is set, the legacy tags (TFCD and TFUA) are not sent with ad requests; the under-age-of-consent flag still goes to the consent form (UMP). Google does not document using both together, so the conflict is avoided this way and the core logs a warning.

These are client-side limits. Bring the app-level blocking and content settings in AdMob to the same level.

## Ad audio

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn audio_settings_changed(mut ads: AdsCtl) {
    ads.set_app_muted(true);  // if the game is muted, mute ads too
    ads.set_app_volume(0.5);  // 0.0 ..= 1.0, following the game's volume
}
```

If called before the SDK starts, the value is stored and applied once it does.

## Test mode and test devices

- **Test mode** is on by default in debug builds: Google's test units are used instead of your units (`bevy_mobile_ads::test_units`). In release builds pass `.with_test_mode(false)`.
- **To try live units** during development, make the phone a test device: `.with_test_devices([...])` or **Settings › Test devices** in AdMob.
- Clicking or repeatedly viewing your own live ads counts as invalid traffic and can get the AdMob account suspended.

## Debugging tools

| Call | Effect |
|---|---|
| `open_ad_inspector()` | Opens Google Ad Inspector. `AdInspectorClosed` arrives when it closes. |
| `open_debug_menu(name)` | Opens Google's ad debug menu for the slot's unit (the test unit in test mode). |
| `reset_consent()` | Clears stored consent; the form is shown again on next launch. **Testing only.** |

Do not expose these calls to players in release builds.

## Engine-agnostic use

For a game without Bevy, or an engine with its own loop, use the core directly:

```toml
[dependencies]
bevy_mobile_ads = { git = "https://github.com/veriset-dev/bevy-mobile-ads", default-features = false }
```

```rust
use bevy_mobile_ads::prelude::*;
use bevy_mobile_ads::test_units as tu;

let mut ads = AdsCore::new(AdsConfig::new([
    AdSlot::rewarded("reward", AdUnit::new(tu::ANDROID_REWARDED, tu::IOS_REWARDED)).preload(),
]));
ads.start(); // consent flow + SDK

// Once per frame in the game loop:
for event in ads.update() {
    if let AdEvent::RewardEarned { reward, .. } = event {
        // grant the reward
        let _ = reward;
    }
}
```

- There must be a single `AdsCore` per process; creating a new one stops the old one from receiving events.
- On Android, pass the Activity before `AdsCore::new`: `bevy_mobile_ads::android::set_activity(app.vm_as_ptr(), app.activity_as_ptr())`. The Bevy plugin does this itself. Details: [Android setup](setup-android.md#activity-without-the-bevy-plugin).
- A complete example: `sample/rust/src/lib.rs`.

## Unit testing

On desktop (any target other than Android and iOS) the core runs against a mock backend that replies to every request immediately. Configure it with `mock()`:

```rust
use bevy_mobile_ads::prelude::*;

let mut ads = AdsCore::new(AdsConfig::new([
    AdSlot::rewarded("reward", AdUnit::new("a", "i")).preload(),
]));
let mock = ads.mock().expect("mock backend on desktop");
mock.set_fill(true);                 // false: loads fail with "no fill"
mock.set_consent_granted(true);      // false: behaves as if consent was denied
mock.set_reward("coins", 10);        // reward delivered by rewarded shows
ads.start();
```

`MockControl` also exposes the last audio settings (`audio()`) and SSV identifiers (`ssv()`).
