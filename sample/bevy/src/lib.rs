//! Bevy örneği: DefaultPlugins + AdsPlugin. Afiş → geçiş → ödüllü reklam; her olay "BEVY_ORNEK" önekiyle loglanır.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowMode};
use bevy_mobile_ads::prelude::*;
use bevy_mobile_ads::test_units as tu;

/// Hem Bevy loguna hem stderr'e yazar: iOS'ta `devicectl … --console` / `simctl launch --console-pty` stderr'i gösterir.
macro_rules! say {
    ($($t:tt)*) => {{ let s = format!($($t)*); info!("{s}"); eprintln!("{s}"); }};
}

#[bevy_main]
pub fn main() {
    App::new()
        // Mobilde pencere ekranı kaplamalı: varsayılan 1280×720 iOS'ta görünümü ekrandan büyük açar ve afiş sığmaz.
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary), ..default() }),
            ..default()
        }))
        .add_plugins(
            AdsPlugin::new([
                AdSlot::banner("menu", AdUnit::new(tu::ANDROID_BANNER, tu::IOS_BANNER), BannerPosition::Bottom).auto_reload(),
                AdSlot::interstitial("ara", AdUnit::new(tu::ANDROID_INTERSTITIAL, tu::IOS_INTERSTITIAL)).preload().auto_reload(),
                AdSlot::rewarded("odul", AdUnit::new(tu::ANDROID_REWARDED, tu::IOS_REWARDED)).preload().auto_reload(),
            ])
            .with_max_ad_content_rating(ContentRating::General),
        )
        .add_systems(Startup, || say!("BEVY_ORNEK basladi"))
        .add_systems(Update, (flow, paused_log.run_if(fullscreen_ad_showing)))
        .run();
}

fn flow(mut ads: AdsCtl, mut events: MessageReader<AdEvent>, mut started: Local<bool>) {
    for e in events.read() {
        say!("BEVY_ORNEK olay {e:?}");
        match e {
            AdEvent::Initialized => ads.show("menu"),
            AdEvent::Shown { slot } if slot == "menu" => say!("BEVY_ORNEK afis yuksekligi {}", ads.banner_height("menu")),
            AdEvent::Dismissed { slot } if slot == "ara" => ads.show("odul"),
            AdEvent::RewardEarned { reward, .. } => say!("BEVY_ORNEK odul {} {}", reward.amount, reward.kind),
            _ => {}
        }
    }
    if !*started && ads.is_ready("ara") && ads.is_banner_visible("menu") {
        *started = true;
        ads.show("ara");
    }
}

fn paused_log(mut once: Local<bool>) {
    if !*once { *once = true; say!("BEVY_ORNEK oyun duraklatildi: tam ekran reklam acik"); }
}

/// iOS giriş noktası: Xcode kabuğundaki `main` bunu çağırır (`#[bevy_main]` yalnız Android girişini üretir).
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn main_rs() {
    main();
}
