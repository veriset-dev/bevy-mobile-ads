//! Bevy 0.20 eklentisi: [`AdsCore`]'u kaynak olarak koyar, her karenin başında olayları [`AdEvent`] mesajı olarak yayar.

use bevy::prelude::*;

use crate::config::{AdSlot, AdsConfig, AgeTreatment, ContentRating, DebugGeography};
use crate::core::AdsCore;
use crate::event::AdEvent;

/// Reklam çekirdeği kaynağı. Okumak için `Res<Ads>`, istek için [`AdsCtl`].
#[derive(Resource, Deref, DerefMut)]
pub struct Ads(pub AdsCore);

/// İstek göndermek için sistem parametresi: `ads.show("odul")`, `ads.show_if_ready("ara")`, `ads.hide("menu")`.
pub type AdsCtl<'w> = ResMut<'w, Ads>;

/// Tam ekran reklam açıkken `true`: `.run_if(not(fullscreen_ad_showing))` ile oyunu duraklatın.
pub fn fullscreen_ad_showing(ads: Option<Res<Ads>>) -> bool { ads.is_some_and(|a| a.is_fullscreen_showing()) }

pub struct AdsPlugin { cfg: AdsConfig }

impl AdsPlugin {
    pub fn new(slots: impl IntoIterator<Item = AdSlot>) -> Self { Self { cfg: AdsConfig::new(slots) } }
    pub fn from_config(cfg: AdsConfig) -> Self { Self { cfg } }
    /// Varsayılan: hata ayıklama derlemesinde açık. Yayın derlemesinde gerçek kimlikler için `false`.
    pub fn with_test_mode(mut self, on: bool) -> Self { self.cfg.test_mode = on; self }
    pub fn with_test_devices(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self { self.cfg.test_device_ids = ids.into_iter().map(Into::into).collect(); self }
    pub fn with_debug_geography(mut self, g: DebugGeography) -> Self { self.cfg.debug_geography = g; self }
    #[deprecated(note = "Google eski TFCD etiketini kaldırdı: with_age_treatment(AgeTreatment::Child) kullanın")]
    pub fn with_child_directed(mut self, yes: bool) -> Self { self.cfg.child_directed = Some(yes); self }
    pub fn with_under_age_of_consent(mut self, yes: bool) -> Self { self.cfg.under_age_of_consent = yes; self }
    pub fn with_age_treatment(mut self, a: AgeTreatment) -> Self { self.cfg.age_treatment = Some(a); self }
    pub fn with_max_ad_content_rating(mut self, r: ContentRating) -> Self { self.cfg.max_ad_content_rating = Some(r); self }
}

impl Plugin for AdsPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_os = "android")]
        if let Some(a) = bevy::android::ANDROID_APP.get() { crate::android::set_activity(a.vm_as_ptr(), a.activity_as_ptr()); }
        app.add_message::<AdEvent>()
            .insert_resource(Ads(AdsCore::new(self.cfg.clone())))
            .add_systems(Startup, |mut ads: ResMut<Ads>| ads.start())
            .add_systems(First, pump);
    }
}

fn pump(mut ads: ResMut<Ads>, mut out: MessageWriter<AdEvent>) {
    for e in ads.update() { out.write(e); }
}
