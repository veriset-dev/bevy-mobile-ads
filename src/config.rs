//! Reklam yuvaları ve başlangıç ayarları.

/// Bir yuvanın iki platformdaki reklam birimi kimliği (`ca-app-pub-…/…`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdUnit { pub android: String, pub ios: String }
impl AdUnit {
    pub fn new(android: impl Into<String>, ios: impl Into<String>) -> Self { Self { android: android.into(), ios: ios.into() } }
    /// Çalışılan platformun kimliği (masaüstünde Android'inki; sahte arka uç kimliğe bakmaz).
    pub fn current(&self) -> &str { if cfg!(target_os = "ios") { &self.ios } else { &self.android } }
}

/// Reklam biçimi. Sayısal değerler köprülerle (Java / Objective-C) ortaktır, değiştirmeyin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AdFormat { Banner = 0, Interstitial = 1, Rewarded = 2, RewardedInterstitial = 3, AppOpen = 4 }
impl AdFormat {
    pub fn is_fullscreen(self) -> bool { self != AdFormat::Banner }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerPosition { Top = 0, #[default] Bottom = 1 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerSize {
    /// Ekran genişliğine uyan sabitlenmiş uyarlanabilir afiş (Google'ın önerdiği).
    #[default] Adaptive = 0,
    /// 320×50
    Standard = 1,
    /// 300×250
    MediumRectangle = 2,
    /// 320×100
    Large = 3,
}

/// Oyunun reklam gösterdiği bir yer: adı oyun seçer ("odul", "bolum_sonu" …).
#[derive(Clone, Debug)]
pub struct AdSlot {
    pub name: String,
    pub format: AdFormat,
    pub unit: AdUnit,
    /// SDK hazır olur olmaz yükle.
    pub preload: bool,
    /// Tam ekran reklam gösterildikten sonra sıradakini yükle; yükleme hatasında 2, 4 … 64 sn arayla yeniden dene.
    pub auto_reload: bool,
    pub banner_position: BannerPosition,
    pub banner_size: BannerSize,
}
impl AdSlot {
    pub fn new(name: impl Into<String>, format: AdFormat, unit: AdUnit) -> Self {
        Self { name: name.into(), format, unit, preload: false, auto_reload: false, banner_position: BannerPosition::Bottom, banner_size: BannerSize::Adaptive }
    }
    pub fn banner(name: impl Into<String>, unit: AdUnit, position: BannerPosition) -> Self {
        Self { banner_position: position, ..Self::new(name, AdFormat::Banner, unit) }
    }
    pub fn interstitial(name: impl Into<String>, unit: AdUnit) -> Self { Self::new(name, AdFormat::Interstitial, unit) }
    pub fn rewarded(name: impl Into<String>, unit: AdUnit) -> Self { Self::new(name, AdFormat::Rewarded, unit) }
    pub fn rewarded_interstitial(name: impl Into<String>, unit: AdUnit) -> Self { Self::new(name, AdFormat::RewardedInterstitial, unit) }
    pub fn app_open(name: impl Into<String>, unit: AdUnit) -> Self { Self::new(name, AdFormat::AppOpen, unit) }
    pub fn preload(mut self) -> Self { self.preload = true; self }
    pub fn auto_reload(mut self) -> Self { self.auto_reload = true; self }
    pub fn size(mut self, size: BannerSize) -> Self { self.banner_size = size; self }
}

/// UMP test bölgesi: izin formunu AB dışında denemek için (yalnız test cihazlarında geçerli).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DebugGeography { #[default] Disabled = 0, Eea = 1, NotEea = 2, RegulatedUsState = 3, Other = 4 }

/// Reklam isteğine giden yaş işlemi (Google'ın `ageRestrictedTreatment`'ı; eski TFCD/TFUA'nın yerini alıyor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgeTreatment { Unspecified = 0, Child = 1, Teen = 2 }

/// En yüksek reklam içerik derecesi: bütün Google reklamları bu derecede ya da altında olur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentRating { General, ParentalGuidance, Teen, MatureAudience }
impl ContentRating {
    /// İki köprünün ortak kodu (Android'deki dizgelerle aynı).
    pub(crate) fn code(self) -> &'static str {
        match self { Self::General => "G", Self::ParentalGuidance => "PG", Self::Teen => "T", Self::MatureAudience => "MA" }
    }
}

/// Tüm ayarlar. [`AdsConfig::new`] varsayılanları: hata ayıklama derlemesinde test modu açık.
#[derive(Clone, Debug)]
pub struct AdsConfig {
    pub slots: Vec<AdSlot>,
    /// Açıkken her yuva Google'ın herkese açık test birimini kullanır (gerçek kimlik yanlışlıkla tıklanmaz).
    pub test_mode: bool,
    /// Gerçek reklamı test reklamı olarak gösterecek cihazlar (logcat / Xcode konsolu kimliği yazar).
    pub test_device_ids: Vec<String>,
    pub debug_geography: DebugGeography,
    /// İzin formunu her açılışta yeniden göster (yalnız test cihazında).
    pub force_consent_testing: bool,
    /// Kullanıcı izin yaşının altında (TFUA): UMP'ye her zaman, reklam isteğine yalnız `age_treatment` yoksa gider.
    pub under_age_of_consent: bool,
    /// Çocuklara yönelik içerik (eski TFCD, COPPA). `None`: belirtilmedi. `age_treatment` verilirse gönderilmez;
    /// yeni oyunlarda `age_treatment: Some(AgeTreatment::Child)` kullanın.
    pub child_directed: Option<bool>,
    /// Yeni yaş işlemi (Google'ın önerdiği). Verilirse eski TFCD/TFUA reklam isteğine gitmez. `None`: gönderilmez.
    pub age_treatment: Option<AgeTreatment>,
    /// En yüksek içerik derecesi. `None`: Google varsayılanı.
    pub max_ad_content_rating: Option<ContentRating>,
}
impl AdsConfig {
    pub fn new(slots: impl IntoIterator<Item = AdSlot>) -> Self {
        Self { slots: slots.into_iter().collect(), test_mode: cfg!(debug_assertions), test_device_ids: Vec::new(), debug_geography: DebugGeography::Disabled,
               force_consent_testing: false, under_age_of_consent: false, child_directed: None,
               age_treatment: None, max_ad_content_rating: None }
    }
}

/// Google'ın herkese açık test kimlikleri (https://developers.google.com/admob/android/test-ads, …/ios/test-ads).
/// Bunlarla tıklamak hesaba zarar vermez; yayından önce gerçek kimliklerle değiştirin.
pub mod test_units {
    pub const ANDROID_APP_ID: &str = "ca-app-pub-3940256099942544~3347511713";
    pub const IOS_APP_ID: &str = "ca-app-pub-3940256099942544~1458002511";

    pub const ANDROID_BANNER: &str = "ca-app-pub-3940256099942544/9214589741";
    pub const ANDROID_INTERSTITIAL: &str = "ca-app-pub-3940256099942544/1033173712";
    pub const ANDROID_REWARDED: &str = "ca-app-pub-3940256099942544/5224354917";
    pub const ANDROID_REWARDED_INTERSTITIAL: &str = "ca-app-pub-3940256099942544/5354046379";
    pub const ANDROID_APP_OPEN: &str = "ca-app-pub-3940256099942544/9257395921";

    pub const IOS_BANNER: &str = "ca-app-pub-3940256099942544/2435281174";
    pub const IOS_INTERSTITIAL: &str = "ca-app-pub-3940256099942544/4411468910";
    pub const IOS_REWARDED: &str = "ca-app-pub-3940256099942544/1712485313";
    pub const IOS_REWARDED_INTERSTITIAL: &str = "ca-app-pub-3940256099942544/6978759866";
    pub const IOS_APP_OPEN: &str = "ca-app-pub-3940256099942544/5575463023";

    use super::{AdFormat, AdUnit};
    /// Biçimin iki platformluk test birimi.
    pub fn for_format(f: AdFormat) -> AdUnit {
        match f {
            AdFormat::Banner => AdUnit::new(ANDROID_BANNER, IOS_BANNER),
            AdFormat::Interstitial => AdUnit::new(ANDROID_INTERSTITIAL, IOS_INTERSTITIAL),
            AdFormat::Rewarded => AdUnit::new(ANDROID_REWARDED, IOS_REWARDED),
            AdFormat::RewardedInterstitial => AdUnit::new(ANDROID_REWARDED_INTERSTITIAL, IOS_REWARDED_INTERSTITIAL),
            AdFormat::AppOpen => AdUnit::new(ANDROID_APP_OPEN, IOS_APP_OPEN),
        }
    }
}
