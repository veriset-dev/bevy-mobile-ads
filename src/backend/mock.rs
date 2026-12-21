//! Masaüstü / test arka ucu: her isteğe anında yanıt verir. [`MockControl`] ile dolum, izin ve ödül ayarlanır.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;

use super::{emit, kind, Backend, InitOptions, Raw};
use crate::config::{AdFormat, BannerPosition, BannerSize};

/// Sahte arka ucun ayarları (`AdsCore::mock()`).
pub struct MockControl {
    fill: AtomicBool,
    /// 0 bilinmiyor, 1 gerekmiyor, 2 gerekli (reklam yok), 3 alındı
    consent: AtomicI32,
    reward: Mutex<(String, i32)>,
    /// Köprüye son giden ses ayarları ve SSV (testler okur).
    audio: Mutex<(Option<bool>, Option<f32>)>,
    ssv: Mutex<Option<(String, String)>>,
}
impl Default for MockControl {
    fn default() -> Self {
        Self { fill: AtomicBool::new(true), consent: AtomicI32::new(1), reward: Mutex::new(("coins".into(), 10)),
               audio: Mutex::new((None, None)), ssv: Mutex::new(None) }
    }
}
impl MockControl {
    /// `false`: yüklemeler "dolum yok" hatası verir.
    pub fn set_fill(&self, fill: bool) { self.fill.store(fill, Ordering::Relaxed); }
    /// `false`: izin gerekli ve verilmedi, SDK başlamaz. `init` öncesi çağrılmalı.
    pub fn set_consent_granted(&self, granted: bool) { self.consent.store(if granted { 1 } else { 2 }, Ordering::Relaxed); }
    pub fn set_reward(&self, kind: &str, amount: i32) { *self.reward.lock().unwrap() = (kind.into(), amount); }
    /// Köprüye son giden (sessiz, ses düzeyi).
    pub fn audio(&self) -> (Option<bool>, Option<f32>) { *self.audio.lock().unwrap() }
    /// Köprüye son giden (kullanıcı kimliği, özel veri).
    pub fn ssv(&self) -> Option<(String, String)> { self.ssv.lock().unwrap().clone() }
}

#[derive(Default)]
pub struct Mock { ctl: MockControl, formats: Mutex<Vec<(i32, AdFormat)>> }

fn ev(kind: i32, slot: i32) -> Raw { Raw { kind, slot, code: 0, value: 0, a: None, b: None } }

impl Backend for Mock {
    fn init(&self, _: &InitOptions) {
        let st = self.ctl.consent.load(Ordering::Relaxed);
        let can = st != 2;
        emit(Raw { kind: kind::CONSENT, slot: -1, code: st, value: can as i64, a: None, b: None });
        if can { emit(ev(kind::INITIALIZED, -1)); }
    }
    fn load(&self, slot: i32, format: AdFormat, _: &str, _: BannerPosition, _: BannerSize) {
        self.formats.lock().unwrap().retain(|(s, _)| *s != slot);
        self.formats.lock().unwrap().push((slot, format));
        if self.ctl.fill.load(Ordering::Relaxed) { emit(ev(kind::LOADED, slot)); }
        else { emit(Raw { kind: kind::FAILED_LOAD, slot, code: 3, value: 0, a: Some("No fill (mock)".into()), b: None }); }
    }
    fn show(&self, slot: i32) {
        let f = self.formats.lock().unwrap().iter().find(|(s, _)| *s == slot).map(|(_, f)| *f);
        emit(ev(kind::SHOWN, slot));
        emit(ev(kind::IMPRESSION, slot));
        if matches!(f, Some(AdFormat::Rewarded | AdFormat::RewardedInterstitial)) {
            let (k, n) = self.ctl.reward.lock().unwrap().clone();
            emit(Raw { kind: kind::REWARD, slot, code: n, value: 0, a: Some(k), b: None });
        }
        if f.is_some_and(AdFormat::is_fullscreen) { emit(ev(kind::DISMISSED, slot)); }
    }
    fn hide(&self, _: i32) {}
    fn show_privacy_options(&self) { emit(ev(kind::PRIVACY_CLOSED, -1)); }
    fn set_muted(&self, muted: bool) { self.ctl.audio.lock().unwrap().0 = Some(muted); }
    fn set_volume(&self, volume: f32) { self.ctl.audio.lock().unwrap().1 = Some(volume); }
    fn set_ssv(&self, user_id: &str, custom_data: &str) { *self.ctl.ssv.lock().unwrap() = Some((user_id.into(), custom_data.into())); }
    fn open_ad_inspector(&self) { emit(ev(kind::INSPECTOR_CLOSED, -1)); }
    fn open_debug_menu(&self, _: &str) {}
    fn reset_consent(&self) { self.ctl.consent.store(0, Ordering::Relaxed); }
    fn mock(&self) -> Option<&MockControl> { Some(&self.ctl) }
}
