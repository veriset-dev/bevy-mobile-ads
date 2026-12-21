// Bevy Mobile Ads iOS köprüsü — Rust (bevy_mobile_ads crate, src/backend/ios.rs) bu işlevleri çağırır.
// Numaralar Rust'taki AdFormat / backend::kind ile ortaktır.
#pragma once
#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

void veriset_ads_ios_init(const char *test_ids, int32_t debug_geography, bool force_testing, bool under_age, int32_t child_directed,
                          int32_t age_treatment, const char *max_rating);
void veriset_ads_ios_load(int32_t slot, int32_t format, const char *unit, int32_t position, int32_t size);
void veriset_ads_ios_show(int32_t slot);
void veriset_ads_ios_hide(int32_t slot);
void veriset_ads_ios_privacy_options(void);
void veriset_ads_ios_set_muted(bool muted);
void veriset_ads_ios_set_volume(float volume);
void veriset_ads_ios_set_ssv(const char *user_id, const char *custom_data);
void veriset_ads_ios_ad_inspector(void);
void veriset_ads_ios_debug_menu(const char *unit);
void veriset_ads_ios_reset_consent(void);

// Rust tarafında tanımlı (#[no_mangle]); köprü her olayda çağırır.
void veriset_ads_on_event(int32_t kind, int32_t slot, int32_t code, int64_t value, const char *a, const char *b);

#ifdef __cplusplus
}
#endif
