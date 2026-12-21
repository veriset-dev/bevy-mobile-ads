//! Bevy Mobile Ads örnek akışı: afiş → geçiş reklamı → ödüllü reklam → Ad Inspector → izni sıfırlama + hata ayıklama menüsü. Her olay "VerisetSample" etiketiyle loglanır.
//! Android: GameActivity (`android_main`). iOS: Objective-C kabuğu `veriset_sample_start` / `veriset_sample_tick` çağırır.

use std::time::{Duration, Instant};

use bevy_mobile_ads::prelude::*;
use bevy_mobile_ads::test_units as tu;

pub struct Sample { ads: AdsCore, t0: Instant, step: u8, first: String, delay: u64, probe: bool, extra: bool }

fn env(k: &str) -> Option<String> { std::env::var(k).ok().or_else(|| android_env(k)).filter(|v| !v.is_empty()) }

/// Android'de uygulamaya ortam değişkeni verilemez: aynı anahtarlar uygulamanın kendi dosyasından okunur
/// (`adb shell run-as org.veriset.ads.sample sh -c 'mkdir -p files; echo KEY=VAL > files/sample.env'`).
#[cfg(target_os = "android")]
fn android_env(k: &str) -> Option<String> {
    let s = std::fs::read_to_string("/data/data/org.veriset.ads.sample/files/sample.env").ok()?;
    s.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=').map(|v| v.trim().to_string()))
}
#[cfg(not(target_os = "android"))]
fn android_env(_: &str) -> Option<String> { None }

impl Sample {
    pub fn new() -> Self {
        // Gerçek birimlerle deneme (ortamdan, yalnız bu platformun kimlikleri): VERISET_SAMPLE_UNITS="afiş,geçiş,ödüllü".
        // Telefon VERISET_SAMPLE_TEST_DEVICES ile test cihazı yapılmazsa gerçek reklam gelir: tıklamayın.
        let real: Option<Vec<String>> = env("VERISET_SAMPLE_UNITS").map(|v| v.split(',').map(|s| s.trim().to_string()).collect());
        let unit = |i: usize, android: &str, ios: &str| match real.as_ref().and_then(|u| u.get(i)) {
            Some(u) => AdUnit::new(u.clone(), u.clone()),
            None => AdUnit::new(android, ios),
        };
        let mut cfg = AdsConfig::new([
            AdSlot::banner("menu", unit(0, tu::ANDROID_BANNER, tu::IOS_BANNER), BannerPosition::Bottom),
            AdSlot::interstitial("ara", unit(1, tu::ANDROID_INTERSTITIAL, tu::IOS_INTERSTITIAL)).preload(),
            AdSlot::rewarded("odul", unit(2, tu::ANDROID_REWARDED, tu::IOS_REWARDED)).preload(),
            AdSlot::rewarded_interstitial("odul_ara", unit(3, tu::ANDROID_REWARDED_INTERSTITIAL, tu::IOS_REWARDED_INTERSTITIAL)).preload(),
            AdSlot::app_open("acilis", unit(4, tu::ANDROID_APP_OPEN, tu::IOS_APP_OPEN)).preload(),
        ]);
        // VERISET_SAMPLE_EXTRA=1: AB bölgesi taklidi (izin formu + gizlilik seçenekleri), sonra ödüllü geçiş → açılış → gizlilik formu.
        let extra = env("VERISET_SAMPLE_EXTRA").is_some();
        if extra { cfg.debug_geography = bevy_mobile_ads::DebugGeography::Eea; }
        cfg.test_mode = real.is_none();
        cfg.test_device_ids = env("VERISET_SAMPLE_TEST_DEVICES").map(|v| v.split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
        log::info!("BIRIMLER {} TEST_CIHAZLARI {:?}", if real.is_some() { "gercek" } else { "google-test" }, cfg.test_device_ids);
        cfg.age_treatment = Some(AgeTreatment::Teen);
        cfg.max_ad_content_rating = Some(ContentRating::General);
        let mut ads = AdsCore::new(cfg);
        ads.set_reward_verification("ornek-oyuncu", "veriset-ornek"); // ödüllü gösterimlere SSV kimliği
        ads.set_app_muted(true); // SDK başlamadan: çekirdek başlayınca gönderir
        ads.set_app_volume(0.5);
        ads.start();
        // Simülatörde dokunmadan denemek için: VERISET_SAMPLE_FIRST=odul, VERISET_SAMPLE_DELAY=12
        let first = env("VERISET_SAMPLE_FIRST").unwrap_or_else(|| "ara".into());
        let delay = env("VERISET_SAMPLE_DELAY").and_then(|v| v.parse().ok()).unwrap_or(6);
        // VERISET_SAMPLE_PROBE=1: hiçbir reklam gösterme (yalnız yükle; SDK'nın yazdığı test cihazı kimliğini almak için)
        let probe = env("VERISET_SAMPLE_PROBE").is_some();
        Self { ads, t0: Instant::now(), step: 0, first, delay, probe, extra }
    }

    /// Senaryo: başlayınca afiş; 6 sn sonra geçiş; o kapanınca ödüllü (ilk tam ekran ve gecikme ortamdan değişir).
    pub fn tick(&mut self) {
        for e in self.ads.update() {
            log::info!("OLAY {e:?}");
            match &e {
                AdEvent::ConsentChanged(c) => log::info!("IZIN {:?} istenebilir={} gizlilik_dugmesi={}", c.status, c.can_request_ads, c.privacy_options_required),
                AdEvent::Initialized if self.extra => { self.step = 9; self.ads.show("menu"); self.ads.show("odul_ara"); }
                AdEvent::Dismissed { slot } if slot == "odul_ara" => self.ads.show("acilis"),
                AdEvent::Dismissed { slot } if slot == "acilis" => {
                    log::info!("GIZLILIK FORMU ACILIYOR gerekli={}", self.ads.consent().privacy_options_required);
                    self.ads.show_privacy_options();
                }
                AdEvent::PrivacyOptionsClosed { error } => {
                    log::info!("GIZLILIK FORMU KAPANDI hata={error:?}; izin sifirlaniyor, sonraki acilista form yeniden gelmeli");
                    self.ads.reset_consent();
                }
                AdEvent::Initialized if !self.probe => self.ads.show("menu"),
                // Ad Inspector yalnız test cihazında açılır: hata gelirse bu cihaz test cihazı değildir.
                AdEvent::Initialized => self.ads.open_ad_inspector(),
                AdEvent::Shown { slot } if slot == "menu" => log::info!("AFIS YUKSEKLIGI {}", self.ads.banner_height("menu")),
                AdEvent::Dismissed { slot } if slot == "ara" => { self.step = 2; self.ads.show("odul"); }
                AdEvent::Dismissed { slot } if slot == "odul" => self.ads.open_ad_inspector(),
                AdEvent::AdInspectorClosed { .. } if !self.probe => { self.ads.reset_consent(); self.ads.open_debug_menu("ara"); }
                AdEvent::RewardEarned { reward, .. } => log::info!("ODUL KAZANILDI {} {}", reward.amount, reward.kind),
                _ => {}
            }
        }
        if !self.probe && self.step == 0 && self.t0.elapsed() > Duration::from_secs(self.delay) && self.ads.show_if_ready(&self.first) { self.step = 1; }
    }
}

impl Default for Sample { fn default() -> Self { Self::new() } }

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use android_activity::{MainEvent, PollEvent};
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("VerisetSample"));
    log::info!("örnek başladı");
    bevy_mobile_ads::android::set_activity(app.vm_as_ptr(), app.activity_as_ptr());
    let mut s = Sample::new();
    let mut quit = false;
    while !quit {
        app.poll_events(Some(Duration::from_millis(50)), |e| { if let PollEvent::Main(MainEvent::Destroy) = e { quit = true; } });
        // Afiş katmanı dokunmayı oyuna geçiriyor mu: her basış loglanır.
        if let Ok(mut it) = app.input_events_iter() {
            while it.next(|e| {
                if let android_activity::input::InputEvent::MotionEvent(m) = e {
                    if m.action() == android_activity::input::MotionAction::Down {
                        let p = m.pointer_at_index(0);
                        log::info!("DOKUNMA {:.0},{:.0}", p.x(), p.y());
                    }
                }
                android_activity::InputStatus::Unhandled
            }) {}
        }
        s.tick();
    }
    log::info!("android_main bitti");
}

#[cfg(target_os = "ios")]
mod ios {
    use super::Sample;
    use std::sync::Mutex;
    static S: Mutex<Option<Sample>> = Mutex::new(None);

    unsafe extern "C" { fn veriset_sample_log(s: *const std::ffi::c_char); }
    struct Stderr;
    impl log::Log for Stderr {
        fn enabled(&self, _: &log::Metadata) -> bool { true }
        fn log(&self, r: &log::Record) {
            if r.level() <= log::Level::Info {
                let s = std::ffi::CString::new(format!("{}: {}", r.level(), r.args())).unwrap_or_default();
                unsafe { veriset_sample_log(s.as_ptr()) }
            }
        }
        fn flush(&self) {}
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn veriset_sample_start() {
        let _ = log::set_logger(&Stderr).map(|_| log::set_max_level(log::LevelFilter::Info));
        log::info!("örnek başladı");
        *S.lock().unwrap() = Some(Sample::new());
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn veriset_sample_tick() { if let Some(s) = S.lock().unwrap().as_mut() { s.tick(); } }
}
