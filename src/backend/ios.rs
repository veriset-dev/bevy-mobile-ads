//! iOS arka ucu: `ios/` Swift paketindeki Objective-C köprüsünü C ABI ile çağırır.
//! Semboller uygulamanın son bağlamasında (Xcode) `VerisetAds` paketinden gelir; köprü bütün SDK çağrılarını ana kuyruğa aktarır.

use std::ffi::{c_char, CStr, CString};

use super::{emit, Backend, InitOptions, Raw};
use crate::config::{AdFormat, BannerPosition, BannerSize};

unsafe extern "C" {
    fn veriset_ads_ios_init(test_ids: *const c_char, debug_geography: i32, force_testing: bool, under_age: bool, child_directed: i32,
                            age_treatment: i32, max_rating: *const c_char);
    fn veriset_ads_ios_load(slot: i32, format: i32, unit: *const c_char, position: i32, size: i32);
    fn veriset_ads_ios_show(slot: i32);
    fn veriset_ads_ios_hide(slot: i32);
    fn veriset_ads_ios_privacy_options();
    fn veriset_ads_ios_set_muted(muted: bool);
    fn veriset_ads_ios_set_volume(volume: f32);
    fn veriset_ads_ios_set_ssv(user_id: *const c_char, custom_data: *const c_char);
    fn veriset_ads_ios_ad_inspector();
    fn veriset_ads_ios_debug_menu(unit: *const c_char);
    fn veriset_ads_ios_reset_consent();
}

pub(crate) struct Ios;

fn cs(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap_or_default() }

impl Backend for Ios {
    fn init(&self, o: &InitOptions) {
        let (ids, rating) = (cs(&o.test_device_ids.join(",")), cs(o.max_rating));
        // SAFETY: köprü dizgeleri çağrı içinde kopyalar.
        unsafe { veriset_ads_ios_init(ids.as_ptr(), o.debug_geography, o.force_consent_testing, o.under_age_of_consent, o.child_directed,
                                      o.age_treatment, rating.as_ptr()) }
    }
    fn load(&self, slot: i32, format: AdFormat, unit: &str, position: BannerPosition, size: BannerSize) {
        let unit = cs(unit);
        unsafe { veriset_ads_ios_load(slot, format as i32, unit.as_ptr(), position as i32, size as i32) }
    }
    fn show(&self, slot: i32) { unsafe { veriset_ads_ios_show(slot) } }
    fn hide(&self, slot: i32) { unsafe { veriset_ads_ios_hide(slot) } }
    fn show_privacy_options(&self) { unsafe { veriset_ads_ios_privacy_options() } }
    fn set_muted(&self, muted: bool) { unsafe { veriset_ads_ios_set_muted(muted) } }
    fn set_volume(&self, volume: f32) { unsafe { veriset_ads_ios_set_volume(volume) } }
    fn set_ssv(&self, user_id: &str, custom_data: &str) {
        let (u, d) = (cs(user_id), cs(custom_data));
        unsafe { veriset_ads_ios_set_ssv(u.as_ptr(), d.as_ptr()) }
    }
    fn open_ad_inspector(&self) { unsafe { veriset_ads_ios_ad_inspector() } }
    fn open_debug_menu(&self, unit: &str) { let u = cs(unit); unsafe { veriset_ads_ios_debug_menu(u.as_ptr()) } }
    fn reset_consent(&self) { unsafe { veriset_ads_ios_reset_consent() } }
}

unsafe fn opt(p: *const c_char) -> Option<String> {
    if p.is_null() { None } else { Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()) }
}

/// Objective-C köprüsü her olayda çağırır (herhangi bir iş parçacığından). Dizgeler çağrı süresince geçerli olmalı.
#[unsafe(no_mangle)]
pub extern "C" fn veriset_ads_on_event(kind: i32, slot: i32, code: i32, value: i64, a: *const c_char, b: *const c_char) {
    let (a, b) = unsafe { (opt(a), opt(b)) };
    emit(Raw { kind, slot, code, value, a, b });
}
