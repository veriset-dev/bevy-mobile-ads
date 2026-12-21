//! # Bevy Mobile Ads
//!
//! Rust oyunlarını Google'ın **resmi** Mobile Ads (AdMob) ve User Messaging Platform (UMP, izin formu) SDK'larına bağlar.
//!
//! - Android: `android/` klasöründeki Java modülü (`org.veriset.ads.VerisetAds`), Rust ona JNI ile bağlanır.
//! - iOS: `ios/` klasöründeki Swift paketi (Objective-C), Rust ona C ABI ile bağlanır.
//! - Masaüstü / test: anında yanıt veren sahte arka uç; oyun telefonsuz çalışır ve test edilir.
//!
//! Motor bağımsız çekirdek [`AdsCore`]'dur; `bevy` özelliği (varsayılan) üstüne [`AdsPlugin`] koyar.
//!
//! ```no_run
//! use bevy::prelude::*;
//! use bevy_mobile_ads::prelude::*;
//! use bevy_mobile_ads::test_units as tu;
//!
//! App::new()
//!     .add_plugins(AdsPlugin::new([
//!         AdSlot::rewarded("odul", AdUnit::new(tu::ANDROID_REWARDED, tu::IOS_REWARDED)).preload().auto_reload(),
//!         AdSlot::banner("menu", AdUnit::new(tu::ANDROID_BANNER, tu::IOS_BANNER), BannerPosition::Bottom),
//!     ]))
//!     .add_systems(Update, |mut ev: MessageReader<AdEvent>| {
//!         for e in ev.read() { if let AdEvent::RewardEarned { slot, reward } = e { println!("{slot}: {} {}", reward.amount, reward.kind); } }
//!     });
//! ```

// README ve docs/ içindeki Rust örnekleri `cargo test` ile derlenir ve çalışır: belge API'den kopamaz.
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../README.md")]
struct _Readme;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../docs/usage.md")]
struct _Usage;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../docs/reward-verification.md")]
struct _RewardVerification;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../docs/troubleshooting.md")]
struct _Troubleshooting;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../README.tr.md")]
struct _ReadmeTr;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../docs/tr/kullanim.md")]
struct _Kullanim;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../docs/tr/odul-dogrulama.md")]
struct _OdulDogrulama;
#[cfg(all(doctest, feature = "bevy"))]
#[doc = include_str!("../docs/tr/sorun-giderme.md")]
struct _SorunGiderme;

mod backend;
mod config;
mod core;
mod event;
#[cfg(feature = "bevy")]
mod plugin;
#[cfg(feature = "ssv")]
pub mod ssv;

pub use config::{test_units, AdFormat, AdSlot, AdUnit, AdsConfig, AgeTreatment, BannerPosition, BannerSize, ContentRating, DebugGeography};
pub use core::AdsCore;
pub use event::{AdError, AdEvent, AdValue, ConsentInfo, ConsentStatus, Reward, SlotState};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use backend::mock::MockControl;
/// Android'e özgü: reklamların bağlanacağı Activity (Bevy eklentisi kendisi verir).
#[cfg(target_os = "android")]
pub mod android { pub use crate::backend::android::set_activity; }
#[cfg(feature = "bevy")]
pub use plugin::{fullscreen_ad_showing, Ads, AdsCtl, AdsPlugin};

pub mod prelude {
    pub use crate::{AdError, AdEvent, AdFormat, AdSlot, AdUnit, AdsConfig, AdsCore, AgeTreatment, BannerPosition, BannerSize, ConsentInfo, ConsentStatus,
                    ContentRating, Reward, SlotState};
    #[cfg(feature = "bevy")]
    pub use crate::{fullscreen_ad_showing, Ads, AdsCtl, AdsPlugin};
}
