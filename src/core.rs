//! Motor bağımsız reklam çekirdeği: yuva durumları, izin kapısı, otomatik yeniden yükleme.
//! Her karede bir kez [`AdsCore::update`] çağrılır; dönen olaylar oyuna iletilir.

use std::sync::mpsc::Receiver;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::backend::{self, kind, Backend, InitOptions, Raw};
use crate::config::{test_units, AdFormat, AdsConfig};
use crate::event::{AdError, AdEvent, AdValue, ConsentInfo, ConsentStatus, Reward, SlotState};

struct Slot {
    state: SlotState,
    /// Yüklenince göster (show() hazır değilken çağrıldı).
    want_show: bool,
    /// SDK başlamadan istenen yükleme.
    pending: bool,
    retry_at: Option<Instant>,
    attempts: u32,
    banner_visible: bool,
    /// Yüklü afişin yüksekliği (mantıksal piksel: Android dp, iOS pt).
    banner_height: f32,
}

pub struct AdsCore {
    cfg: AdsConfig,
    backend: Box<dyn Backend>,
    rx: Mutex<Receiver<Raw>>,
    slots: Vec<Slot>,
    consent: ConsentInfo,
    started: bool,
    initialized: bool,
    /// İzin bilgisi alınamadı (çevrimdışı ilk açılış): bu anda yeniden dene.
    reinit_at: Option<Instant>,
    reinit_tries: u32,
    showing: Option<usize>,
    /// Oyunun istediği reklam sesi; SDK başlayınca (ve sonra her değişimde) köprüye gider.
    muted: Option<bool>,
    volume: Option<f32>,
}

/// 2, 4, 8 … 64 sn
fn backoff(n: u32) -> Duration { Duration::from_secs(2u64.saturating_pow(n.clamp(1, 6))) }

impl AdsCore {
    /// Arka ucu seçer ve olay kanalını açar. Süreçte tek `AdsCore` olmalı.
    pub fn new(cfg: AdsConfig) -> Self {
        let rx = backend::open_channel();
        let slots = cfg.slots.iter().map(|_| Slot { state: SlotState::Empty, want_show: false, pending: false, retry_at: None, attempts: 0, banner_visible: false, banner_height: 0.0 }).collect();
        let backend = backend::platform();
        backend.set_ssv("", ""); // köprü statikleri süreçle yaşar: yeni oturum eski oyuncunun SSV kimliğini devralmasın
        Self { cfg, backend, rx: Mutex::new(rx), slots, consent: ConsentInfo::default(), started: false, initialized: false,
               reinit_at: None, reinit_tries: 0, showing: None, muted: None, volume: None }
    }

    /// İzin akışını ve SDK'yı başlatır (ilk çağrıda; sonrakiler bir şey yapmaz).
    pub fn start(&mut self) {
        if self.started { return; }
        self.started = true;
        self.init_backend();
    }

    fn init_backend(&self) {
        let c = &self.cfg;
        if c.age_treatment.is_some() && (c.child_directed.is_some() || c.under_age_of_consent) {
            log::warn!("bevy_mobile_ads: age_treatment verildi; eski child_directed/under_age_of_consent reklam isteğine gönderilmiyor (UMP'ye under_age gider)");
        }
        self.backend.init(&InitOptions {
            test_device_ids: c.test_device_ids.clone(),
            debug_geography: c.debug_geography as i32,
            force_consent_testing: c.force_consent_testing,
            under_age_of_consent: c.under_age_of_consent,
            child_directed: c.child_directed.map_or(-1, |b| b as i32),
            age_treatment: c.age_treatment.map_or(-1, |a| a as i32),
            max_rating: c.max_ad_content_rating.map_or("", |r| r.code()),
        });
    }

    fn idx(&self, name: &str) -> Option<usize> {
        let i = self.cfg.slots.iter().position(|s| s.name == name);
        if i.is_none() { log::error!("bevy_mobile_ads: bilinmeyen yuva '{name}'"); }
        i
    }

    fn unit(&self, i: usize) -> String {
        let s = &self.cfg.slots[i];
        if self.cfg.test_mode { test_units::for_format(s.format).current().to_owned() } else { s.unit.current().to_owned() }
    }

    fn send_load(&mut self, i: usize) {
        let s = &self.cfg.slots[i];
        let (format, pos, size) = (s.format, s.banner_position, s.banner_size);
        let unit = self.unit(i);
        let st = &mut self.slots[i];
        st.state = SlotState::Loading;
        st.pending = false;
        st.retry_at = None;
        self.backend.load(i as i32, format, &unit, pos, size);
    }

    fn send_show(&mut self, i: usize) {
        if self.cfg.slots[i].format.is_fullscreen() {
            self.slots[i].state = SlotState::Showing;
            self.showing = Some(i);
        } else {
            self.slots[i].banner_visible = true;
        }
        self.slots[i].want_show = false;
        self.backend.show(i as i32);
    }

    /// Yuvayı yükler (yüklü / yükleniyorsa bir şey yapmaz). SDK henüz başlamadıysa başlayınca yüklenir.
    pub fn load(&mut self, name: &str) {
        let Some(i) = self.idx(name) else { return };
        if matches!(self.slots[i].state, SlotState::Loading | SlotState::Ready | SlotState::Showing) { return; }
        if !self.initialized { self.slots[i].pending = true; return; }
        self.send_load(i);
    }

    /// Hazırsa hemen gösterir; değilse yükler ve yüklenince gösterir. Afişte görünür yapar.
    pub fn show(&mut self, name: &str) {
        if self.show_if_ready(name) { return; }
        let Some(i) = self.idx(name) else { return };
        if self.slots[i].state == SlotState::Showing { return; }
        self.slots[i].want_show = true;
        self.load(name);
    }

    /// Yalnız hazırsa gösterir (başka tam ekran reklam açıkken göstermez). Gösterildiyse `true`.
    pub fn show_if_ready(&mut self, name: &str) -> bool {
        let Some(i) = self.idx(name) else { return false };
        if self.slots[i].state != SlotState::Ready { return false; }
        if self.cfg.slots[i].format.is_fullscreen() && self.showing.is_some() { return false; }
        self.send_show(i);
        true
    }

    /// Afişi gizler (yüklü kalır; `show` ile yeniden görünür). Tam ekran reklamlarda etkisiz.
    pub fn hide(&mut self, name: &str) {
        let Some(i) = self.idx(name) else { return };
        self.slots[i].want_show = false;
        if self.cfg.slots[i].format == AdFormat::Banner {
            self.slots[i].banner_visible = false;
            self.backend.hide(i as i32);
        }
    }

    /// UMP gizlilik seçenekleri formu (ayarlar ekranındaki düğme; `consent().privacy_options_required` ise gösterin).
    pub fn show_privacy_options(&self) { self.backend.show_privacy_options(); }

    /// Reklam sesini kapatır/açar (oyunun ses ayarına bağlayın). SDK başlamadan çağrılırsa başlayınca uygulanır.
    pub fn set_app_muted(&mut self, muted: bool) {
        self.muted = Some(muted);
        if self.initialized { self.backend.set_muted(muted); }
    }
    /// Reklam ses düzeyi 0..1 (oyun ses düzeyine göre). SDK başlamadan çağrılırsa başlayınca uygulanır.
    pub fn set_app_volume(&mut self, volume: f32) {
        let v = volume.clamp(0.0, 1.0);
        self.volume = Some(v);
        if self.initialized { self.backend.set_volume(v); }
    }
    /// Ödüllü reklamların sunucu doğrulaması (SSV): Google ödül geri çağrısında `user_id` ve `custom_data`'yı
    /// sunucunuza iletir. Sonraki ödüllü gösterimlerde geçerlidir; ikisi de boşsa gönderilmez.
    pub fn set_reward_verification(&self, user_id: &str, custom_data: &str) { self.backend.set_ssv(user_id, custom_data); }
    /// Google Ad Inspector (yalnız test cihazında açılır). Kapanınca [`AdEvent::AdInspectorClosed`].
    pub fn open_ad_inspector(&self) { self.backend.open_ad_inspector(); }
    /// Google'ın hata ayıklama menüsü, yuvanın reklam birimi için (test modunda test birimi). Yalnız geliştirmede.
    pub fn open_debug_menu(&self, slot: &str) {
        match self.idx(slot) { Some(i) => self.backend.open_debug_menu(&self.unit(i)), None => log::warn!("bevy_mobile_ads: bilinmeyen yuva {slot}") }
    }
    /// İzin durumunu siler (yalnız test için; yayında çağırmayın). Form sonraki açılışta yeniden sorulur.
    pub fn reset_consent(&self) { self.backend.reset_consent(); }

    pub fn is_ready(&self, name: &str) -> bool { self.state(name) == SlotState::Ready }
    pub fn state(&self, name: &str) -> SlotState { self.cfg.slots.iter().position(|s| s.name == name).map_or(SlotState::Empty, |i| self.slots[i].state) }
    pub fn is_banner_visible(&self, name: &str) -> bool { self.cfg.slots.iter().position(|s| s.name == name).is_some_and(|i| self.slots[i].banner_visible) }
    /// Görünen afişin yüksekliği (mantıksal piksel; gizliyse 0). Afiş sistem çubuğunun / güvenli alanın hemen üstünde
    /// durur: oyun alt arayüzünü `güvenli alan + bu değer` kadar yukarıda tutmalı.
    pub fn banner_height(&self, name: &str) -> f32 {
        self.cfg.slots.iter().position(|s| s.name == name).map_or(0.0, |i| if self.slots[i].banner_visible { self.slots[i].banner_height } else { 0.0 })
    }
    /// Tam ekran reklam açık: oyunu ve sesi duraklatın.
    pub fn is_fullscreen_showing(&self) -> bool { self.showing.is_some() }
    pub fn consent(&self) -> &ConsentInfo { &self.consent }
    pub fn is_initialized(&self) -> bool { self.initialized }
    pub fn config(&self) -> &AdsConfig { &self.cfg }

    /// Masaüstü sahte arka ucunun ayarları (telefonda `None`).
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn mock(&self) -> Option<&crate::MockControl> { self.backend.mock() }

    /// Köprüden gelenleri işler, zamanlayıcıları çalıştırır; oyun için olayları döndürür. Her karede bir kez çağırın.
    pub fn update(&mut self) -> Vec<AdEvent> {
        let raws: Vec<Raw> = { let rx = self.rx.lock().unwrap_or_else(|e| e.into_inner()); rx.try_iter().collect() };
        let mut out = Vec::new();
        let now = Instant::now();
        for r in raws { self.apply(r, now, &mut out); }
        if self.reinit_at.is_some_and(|t| now >= t) { self.reinit_at = None; self.init_backend(); }
        if self.initialized {
            for i in 0..self.slots.len() {
                if self.slots[i].retry_at.is_some_and(|t| now >= t) { self.send_load(i); }
            }
        }
        out
    }

    fn apply(&mut self, r: Raw, now: Instant, out: &mut Vec<AdEvent>) {
        let slot_ok = r.slot >= 0 && (r.slot as usize) < self.slots.len();
        let i = r.slot as usize;
        let name = if slot_ok { self.cfg.slots[i].name.clone() } else { String::new() };
        let err = |r: &Raw| AdError { code: r.code, message: r.a.clone().unwrap_or_default() };
        match r.kind {
            kind::CONSENT => {
                self.consent = ConsentInfo {
                    status: match r.code { 1 => ConsentStatus::NotRequired, 2 => ConsentStatus::Required, 3 => ConsentStatus::Obtained, _ => ConsentStatus::Unknown },
                    can_request_ads: r.value & 1 != 0,
                    privacy_options_required: r.value & 2 != 0,
                };
                if let Some(m) = &r.a { log::warn!("bevy_mobile_ads: izin bilgisi hatası: {m}"); }
                // Çevrimdışı ilk açılış: izin bilinmiyor, reklam istenemez; bir süre sonra yeniden sor.
                if !self.consent.can_request_ads && !self.initialized && r.a.is_some() {
                    self.reinit_tries += 1;
                    self.reinit_at = Some(now + backoff(self.reinit_tries + 3));
                }
                out.push(AdEvent::ConsentChanged(self.consent.clone()));
            }
            kind::INITIALIZED => {
                if self.initialized { return; }
                self.initialized = true;
                out.push(AdEvent::Initialized);
                if let Some(m) = self.muted { self.backend.set_muted(m); }
                if let Some(v) = self.volume { self.backend.set_volume(v); }
                for j in 0..self.slots.len() {
                    let s = &self.slots[j];
                    if s.state == SlotState::Empty && (s.pending || self.cfg.slots[j].preload) { self.send_load(j); }
                }
            }
            kind::PRIVACY_CLOSED => out.push(AdEvent::PrivacyOptionsClosed { error: r.a.as_ref().map(|_| err(&r)) }),
            kind::INSPECTOR_CLOSED => out.push(AdEvent::AdInspectorClosed { error: r.a.as_ref().map(|_| err(&r)) }),
            _ if !slot_ok => {}
            kind::LOADED => {
                let s = &mut self.slots[i];
                s.state = SlotState::Ready;
                s.attempts = 0;
                if r.code > 0 { s.banner_height = r.code as f32; }
                out.push(AdEvent::Loaded { slot: name.clone() });
                if self.slots[i].want_show { self.show_if_ready(&name); }
            }
            kind::FAILED_LOAD => {
                let auto = self.cfg.slots[i].auto_reload;
                let s = &mut self.slots[i];
                s.state = SlotState::Failed;
                s.want_show = false;
                if auto { s.attempts += 1; s.retry_at = Some(now + backoff(s.attempts)); }
                out.push(AdEvent::FailedToLoad { slot: name.clone(), error: err(&r) });
            }
            kind::SHOWN => out.push(AdEvent::Shown { slot: name.clone() }),
            kind::FAILED_SHOW | kind::DISMISSED => {
                if self.cfg.slots[i].format.is_fullscreen() {
                    self.slots[i].state = SlotState::Empty;
                    if self.showing == Some(i) { self.showing = None; }
                    if self.cfg.slots[i].auto_reload && self.initialized { self.send_load(i); }
                } else if r.kind == kind::FAILED_SHOW {
                    self.slots[i].banner_visible = false;
                }
                out.push(if r.kind == kind::DISMISSED { AdEvent::Dismissed { slot: name.clone() } } else { AdEvent::FailedToShow { slot: name.clone(), error: err(&r) } });
            }
            kind::IMPRESSION => out.push(AdEvent::Impression { slot: name.clone() }),
            kind::CLICKED => out.push(AdEvent::Clicked { slot: name.clone() }),
            kind::REWARD => out.push(AdEvent::RewardEarned { slot: name.clone(), reward: Reward { kind: r.a.clone().unwrap_or_default(), amount: r.code } }),
            kind::PAID => out.push(AdEvent::Paid { slot: name.clone(), value: AdValue { micros: r.value, currency: r.a.clone().unwrap_or_default(), precision: r.code } }),
            _ => {}
        }
    }
}

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
mod tests {
    use super::*;
    use crate::config::{AdSlot, AdUnit};

    // Kanal süreç genelinde tek: testler aynı anda AdsCore kurmasın.
    static LOCK: Mutex<()> = Mutex::new(());

    fn core(slots: Vec<AdSlot>) -> AdsCore { AdsCore::new(AdsConfig::new(slots)) }
    fn u() -> AdUnit { AdUnit::new("a", "i") }
    /// Köprü yanıtları bir sonraki karede gelir (telefonda da öyle): birkaç kare boşalt.
    fn drain(c: &mut AdsCore) -> Vec<AdEvent> { (0..4).flat_map(|_| c.update()).collect() }

    #[test]
    fn consent_gate_then_rewarded_cycle() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = core(vec![AdSlot::rewarded("odul", u()).auto_reload(), AdSlot::interstitial("ara", u()).preload()]);
        c.load("odul");
        assert_eq!(c.state("odul"), SlotState::Empty, "SDK başlamadan yükleme gönderilmez");
        c.start();
        let ev = drain(&mut c);
        assert!(ev.contains(&AdEvent::Initialized));
        assert!(ev.contains(&AdEvent::Loaded { slot: "odul".into() }), "bekleyen yükleme başlayınca gider");
        assert!(ev.contains(&AdEvent::Loaded { slot: "ara".into() }), "preload");
        assert!(c.show_if_ready("odul"));
        assert!(c.is_fullscreen_showing());
        assert!(!c.show_if_ready("ara"), "tam ekran açıkken ikincisi gösterilmez");
        let ev = drain(&mut c);
        assert!(ev.iter().any(|e| matches!(e, AdEvent::RewardEarned { slot, reward } if slot == "odul" && reward.amount == 10)));
        assert!(ev.contains(&AdEvent::Dismissed { slot: "odul".into() }));
        assert!(!c.is_fullscreen_showing());
        let d = ev.iter().position(|e| *e == AdEvent::Dismissed { slot: "odul".into() }).unwrap();
        assert!(ev[d..].contains(&AdEvent::Loaded { slot: "odul".into() }), "auto_reload kapandıktan sonra yükler");
    }

    #[test]
    fn no_consent_no_ads_and_no_fill_retries() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = core(vec![AdSlot::interstitial("ara", u()).preload().auto_reload()]);
        c.mock().unwrap().set_consent_granted(false);
        c.start();
        let ev = drain(&mut c);
        assert!(!ev.contains(&AdEvent::Initialized));
        assert!(!c.consent().can_request_ads);
        assert_eq!(c.state("ara"), SlotState::Empty);

        let mut c = core(vec![AdSlot::interstitial("ara", u()).auto_reload()]);
        c.mock().unwrap().set_fill(false);
        c.start();
        c.show("ara");
        let ev = drain(&mut c);
        assert!(ev.iter().any(|e| matches!(e, AdEvent::FailedToLoad { .. })));
        assert_eq!(c.state("ara"), SlotState::Failed);
        assert!(c.slots[0].retry_at.is_some(), "hata sonrası yeniden deneme kurulu");
        assert!(!c.slots[0].want_show, "geç dolan reklam beklenmedik anda açılmaz");
    }

    #[test]
    fn banner_show_hide_and_test_units() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut cfg = AdsConfig::new([AdSlot::banner("menu", AdUnit::new("gercek", "gercek"), crate::BannerPosition::Top)]);
        cfg.test_mode = true;
        let mut c = AdsCore::new(cfg);
        assert_eq!(c.unit(0), test_units::ANDROID_BANNER, "test modunda gerçek kimlik gönderilmez");
        c.start();
        c.show("menu");
        drain(&mut c);
        assert!(c.is_banner_visible("menu"));
        assert!(!c.is_fullscreen_showing());
        c.hide("menu");
        assert!(!c.is_banner_visible("menu"));
        assert!(c.is_ready("menu"), "gizlenen afiş yüklü kalır");
    }

    #[test]
    fn audio_waits_for_init_then_ssv_and_inspector() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = core(vec![AdSlot::rewarded("odul", u())]);
        c.set_app_muted(true);
        c.set_app_volume(1.5);
        assert_eq!(c.mock().unwrap().audio(), (None, None), "SDK başlamadan köprüye gitmez");
        c.start();
        drain(&mut c);
        assert_eq!(c.mock().unwrap().audio(), (Some(true), Some(1.0)), "başlayınca gider, ses 0..1'e kırpılır");
        c.set_app_muted(false);
        assert_eq!(c.mock().unwrap().audio().0, Some(false));
        c.set_reward_verification("oyuncu-42", "sandik");
        assert_eq!(c.mock().unwrap().ssv(), Some(("oyuncu-42".into(), "sandik".into())));
        c.open_ad_inspector();
        assert!(drain(&mut c).iter().any(|e| matches!(e, AdEvent::AdInspectorClosed { error: None })));
    }
}
