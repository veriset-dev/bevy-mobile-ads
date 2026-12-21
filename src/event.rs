//! Oyuna giden olaylar ve durum tipleri.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConsentStatus { #[default] Unknown, NotRequired, Required, Obtained }

/// UMP izin durumu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConsentInfo {
    pub status: ConsentStatus,
    /// Reklam istenebilir mi (izin alındı ya da gerekmiyor).
    pub can_request_ads: bool,
    /// Ayarlar ekranında "Gizlilik seçenekleri" düğmesi gösterilmeli (AB/BK'da zorunlu).
    pub privacy_options_required: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdError { pub code: i32, pub message: String }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reward { pub kind: String, pub amount: i32 }

/// Gösterim başına gelir (`Paid`). `micros` / 1_000_000 = para birimi cinsinden değer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdValue { pub micros: i64, pub currency: String, pub precision: i32 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlotState { #[default] Empty, Loading, Ready, Showing, Failed }

/// Oyunun okuduğu olaylar. `slot`: [`crate::AdSlot`] adı.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bevy", derive(bevy::prelude::Message))]
pub enum AdEvent {
    ConsentChanged(ConsentInfo),
    /// Mobile Ads SDK başladı; bekleyen yüklemeler gönderildi.
    Initialized,
    Loaded { slot: String },
    FailedToLoad { slot: String, error: AdError },
    Shown { slot: String },
    FailedToShow { slot: String, error: AdError },
    Impression { slot: String },
    Clicked { slot: String },
    Dismissed { slot: String },
    RewardEarned { slot: String, reward: Reward },
    Paid { slot: String, value: AdValue },
    PrivacyOptionsClosed { error: Option<AdError> },
    /// Ad Inspector kapandı (açılamadıysa hata: test cihazı değil ya da SDK başlamadı).
    AdInspectorClosed { error: Option<AdError> },
}
