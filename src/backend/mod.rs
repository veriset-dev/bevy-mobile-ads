//! Platform arka uçları. Hepsi aynı ham olay biçimini (`Raw`) tek kanala yazar; `AdsCore` bunu her karede boşaltır.
//! Olay türü numaraları Java (`VerisetAds.java`) ve Objective-C (`VerisetAds.m`) ile ortaktır.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use crate::config::{AdFormat, BannerPosition, BannerSize};

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod mock;

pub(crate) mod kind {
    pub const CONSENT: i32 = 0;
    pub const INITIALIZED: i32 = 1;
    pub const LOADED: i32 = 2;
    pub const FAILED_LOAD: i32 = 3;
    pub const SHOWN: i32 = 4;
    pub const FAILED_SHOW: i32 = 5;
    pub const IMPRESSION: i32 = 6;
    pub const CLICKED: i32 = 7;
    pub const DISMISSED: i32 = 8;
    pub const REWARD: i32 = 9;
    pub const PAID: i32 = 10;
    pub const PRIVACY_CLOSED: i32 = 11;
    pub const INSPECTOR_CLOSED: i32 = 12;
}

/// Köprüden gelen ham olay. `slot` yuva sırası (-1: yuvasız), `code`/`value`/`a`/`b` türe göre (bkz. core::apply).
#[derive(Debug, Clone)]
pub(crate) struct Raw { pub kind: i32, pub slot: i32, pub code: i32, pub value: i64, pub a: Option<String>, #[allow(dead_code)] pub b: Option<String> }

/// Köprü geri çağrılarının bağlamı yok (JNI / C); gönderici süreç genelinde tek.
static SENDER: Mutex<Option<Sender<Raw>>> = Mutex::new(None);

pub(crate) fn emit(r: Raw) {
    if let Some(tx) = SENDER.lock().unwrap_or_else(|e| e.into_inner()).as_ref() { let _ = tx.send(r); }
}

/// Yeni kanal açar; önceki `AdsCore`'un alıcısı artık olay almaz (süreçte tek reklam çekirdeği beklenir).
pub(crate) fn open_channel() -> Receiver<Raw> {
    let (tx, rx) = channel();
    *SENDER.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    rx
}

#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))] // sahte arka uç okumaz
pub(crate) struct InitOptions {
    pub test_device_ids: Vec<String>,
    pub debug_geography: i32,
    pub force_consent_testing: bool,
    pub under_age_of_consent: bool,
    /// -1 belirtilmedi, 0 hayır, 1 evet
    pub child_directed: i32,
    /// -1 verilmedi, 0 belirtilmedi, 1 çocuk, 2 genç
    pub age_treatment: i32,
    /// "" belirtilmedi, G / PG / T / MA
    pub max_rating: &'static str,
}

pub(crate) trait Backend: Send + Sync {
    /// İzin akışı (UMP) + izin varsa Mobile Ads SDK başlatma. Sonuç: CONSENT ve INITIALIZED olayları.
    fn init(&self, o: &InitOptions);
    fn load(&self, slot: i32, format: AdFormat, unit: &str, position: BannerPosition, size: BannerSize);
    fn show(&self, slot: i32);
    fn hide(&self, slot: i32);
    fn show_privacy_options(&self);
    /// SDK başladıktan sonra çağrılır (çekirdek bekletir).
    fn set_muted(&self, muted: bool);
    fn set_volume(&self, volume: f32);
    /// Ödüllü reklamların SSV kullanıcı kimliği ve özel verisi; gösterimden hemen önce reklama verilir.
    fn set_ssv(&self, user_id: &str, custom_data: &str);
    fn open_ad_inspector(&self);
    /// Google'ın reklam birimi hata ayıklama menüsü (test reklamı zorlama vb.).
    fn open_debug_menu(&self, unit: &str);
    fn reset_consent(&self);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn mock(&self) -> Option<&mock::MockControl> { None }
}

/// Çalışılan platformun arka ucu. Köprü bulunamazsa (Android'de Java modülü eksik) reklamlar kapalı kalır, hata loglanır.
pub(crate) fn platform() -> Box<dyn Backend> {
    #[cfg(target_os = "android")]
    {
        match android::Android::new() {
            Ok(b) => return Box::new(b),
            Err(e) => { log::error!("bevy_mobile_ads: Android köprüsü yok, reklamlar kapalı: {e}"); return Box::new(Disabled); }
        }
    }
    #[cfg(target_os = "ios")]
    { return Box::new(ios::Ios); }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    { Box::new(mock::Mock::default()) }
}

/// Köprü kurulamadığında: hiçbir şey yapmaz, yüklemeler hata döner.
#[allow(dead_code)]
struct Disabled;
impl Backend for Disabled {
    fn init(&self, _: &InitOptions) {}
    fn load(&self, slot: i32, _: AdFormat, _: &str, _: BannerPosition, _: BannerSize) {
        emit(Raw { kind: kind::FAILED_LOAD, slot, code: -1, value: 0, a: Some("bevy_mobile_ads köprüsü yok".into()), b: None });
    }
    fn show(&self, _: i32) {}
    fn hide(&self, _: i32) {}
    fn show_privacy_options(&self) {}
    fn set_muted(&self, _: bool) {}
    fn set_volume(&self, _: f32) {}
    fn set_ssv(&self, _: &str, _: &str) {}
    fn open_ad_inspector(&self) {
        emit(Raw { kind: kind::INSPECTOR_CLOSED, slot: -1, code: -1, value: 0, a: Some("bevy_mobile_ads köprüsü yok".into()), b: None });
    }
    fn open_debug_menu(&self, _: &str) {}
    fn reset_consent(&self) {}
}
