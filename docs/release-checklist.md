# Release checklist

**English** · [Türkçe](tr/yayin-oncesi.md)

Before submitting to the stores, for each platform:

## AdMob

- [ ] The app is created in AdMob and (after release) linked to its store listing.
- [ ] Live ad units exist for every slot; the IDs are in `AdUnit::new(android, ios)`.
- [ ] Rewarded units have a reward name and amount; units with valuable rewards have an SSV callback URL ([Reward verification](reward-verification.md)).
- [ ] A GDPR message is published under **Privacy & messaging**.
- [ ] Blocking and content settings match the game's audience (sensitive categories off for family games).

## Code

- [ ] `.with_test_mode(false)` in release builds.
- [ ] The team's phones are in `.with_test_devices([...])` or among the test devices in AdMob.
- [ ] Age treatment and maximum content rating match the game's audience ([Age and content settings](usage.md#age-and-content-settings)).
- [ ] The settings screen has a "Privacy options" button while `consent().privacy_options_required` is true.
- [ ] Ad audio follows the game's audio settings (`set_app_muted`, `set_app_volume`).
- [ ] The game pauses during full-screen ads (`fullscreen_ad_showing`).
- [ ] The banner does not cover the game's buttons (`banner_height`).
- [ ] `open_ad_inspector`, `open_debug_menu` and `reset_consent` are not exposed to players.

## Android

- [ ] The **live** AdMob app ID is in the manifest.
- [ ] GameActivity is used.
- [ ] The R8-shrunk release build launches and shows ads on a real device.

## iOS

- [ ] The **live** `GADApplicationIdentifier` is in `Info.plist`.
- [ ] Google's full `SKAdNetworkItems` list.
- [ ] If ATT is used, the `NSUserTrackingUsageDescription` text matches the App Store privacy declaration.
- [ ] The Rust library is a `staticlib` and the `-ObjC` flag is set.

## Final run on a real device

- [ ] Consent form (with `DebugGeography::Eea` for the EU region)
- [ ] Banner, interstitial and rewarded ads; the `RewardEarned` event
- [ ] Ad state after sending the app to the background and back
