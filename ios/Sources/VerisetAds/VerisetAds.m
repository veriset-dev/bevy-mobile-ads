// Bevy Mobile Ads iOS köprüsü: Google Mobile Ads 13 + UMP 3 (resmi SDK'lar).
// Bütün SDK çağrıları ana kuyrukta; durum (gc.ready, gc.banners) yalnız ana kuyruktan değişir.
#import <UIKit/UIKit.h>
#import <AppTrackingTransparency/AppTrackingTransparency.h>
@import GoogleMobileAds;
@import UserMessagingPlatform;
#import "VerisetAds.h"

enum { K_CONSENT = 0, K_INITIALIZED, K_LOADED, K_FAILED_LOAD, K_SHOWN, K_FAILED_SHOW, K_IMPRESSION, K_CLICKED, K_DISMISSED, K_REWARD, K_PAID, K_PRIVACY_CLOSED, K_INSPECTOR_CLOSED };
enum { F_BANNER = 0, F_INTERSTITIAL, F_REWARDED, F_REWARDED_INTERSTITIAL, F_APP_OPEN };

static void emit(int32_t kind, int32_t slot, int32_t code, int64_t value, NSString *a, NSString *b) {
    veriset_ads_on_event(kind, slot, code, value, a.UTF8String, b.UTF8String);
}

static UIViewController *topController(void) {
    UIWindow *win = nil;
    for (UIScene *s in UIApplication.sharedApplication.connectedScenes) {
        if (![s isKindOfClass:UIWindowScene.class]) continue;
        for (UIWindow *w in ((UIWindowScene *)s).windows) { if (w.isKeyWindow) { win = w; break; } }
        if (!win) win = ((UIWindowScene *)s).windows.firstObject;
        if (win) break;
    }
    UIViewController *vc = win.rootViewController;
    while (vc.presentedViewController) vc = vc.presentedViewController;
    return vc;
}

/// Tam ekran ve afiş geri çağrılarını yuva numarasıyla olaya çevirir (SDK temsilciyi zayıf tutar; burada güçlü tutulur).
@interface VAProxy : NSObject <GADFullScreenContentDelegate, GADBannerViewDelegate>
@property(nonatomic) int32_t slot;
@end
@implementation VAProxy
- (void)adWillPresentFullScreenContent:(id<GADFullScreenPresentingAd>)ad { emit(K_SHOWN, self.slot, 0, 0, nil, nil); }
- (void)adDidDismissFullScreenContent:(id<GADFullScreenPresentingAd>)ad { emit(K_DISMISSED, self.slot, 0, 0, nil, nil); }
- (void)ad:(id<GADFullScreenPresentingAd>)ad didFailToPresentFullScreenContentWithError:(NSError *)error {
    emit(K_FAILED_SHOW, self.slot, (int32_t)error.code, 0, error.localizedDescription, nil);
}
- (void)adDidRecordImpression:(id<GADFullScreenPresentingAd>)ad { emit(K_IMPRESSION, self.slot, 0, 0, nil, nil); }
- (void)adDidRecordClick:(id<GADFullScreenPresentingAd>)ad { emit(K_CLICKED, self.slot, 0, 0, nil, nil); }
- (void)ad:(id<GADFullScreenPresentingAd>)ad didRecordPaidEventWithAdValue:(GADAdValue *)v { [self paid:v]; }
// code = afiş yüksekliği (pt ≈ Bevy mantıksal pikseli)
- (void)bannerViewDidReceiveAd:(GADBannerView *)b { emit(K_LOADED, self.slot, (int32_t)lround(b.adSize.size.height), 0, nil, nil); }
- (void)bannerView:(GADBannerView *)b didFailToReceiveAdWithError:(NSError *)error {
    emit(K_FAILED_LOAD, self.slot, (int32_t)error.code, 0, error.localizedDescription, nil);
}
- (void)bannerViewDidRecordImpression:(GADBannerView *)b { emit(K_IMPRESSION, self.slot, 0, 0, nil, nil); }
- (void)bannerViewDidRecordClick:(GADBannerView *)b { emit(K_CLICKED, self.slot, 0, 0, nil, nil); }
- (void)bannerView:(GADBannerView *)b didRecordPaidEventWithAdValue:(GADAdValue *)v { [self paid:v]; }
- (void)paid:(GADAdValue *)v {
    int64_t micros = [v.value decimalNumberByMultiplyingByPowerOf10:6].longLongValue;
    emit(K_PAID, self.slot, (int32_t)v.precision, micros, v.currencyCode, nil);
}
@end

static NSMutableDictionary<NSNumber *, id> *ready;        // yuva -> yüklü tam ekran reklam
static NSMutableDictionary<NSNumber *, GADBannerView *> *banners;
static NSMutableDictionary<NSNumber *, VAProxy *> *proxies;
static BOOL sdkStarted;
static int32_t ageTreatmentOpt = -1;          // -1 verilmedi, 0 belirtilmedi, 1 çocuk, 2 genç
static NSString *maxRatingOpt = @"";          // "" belirtilmedi, G / PG / T / MA
static GADServerSideVerificationOptions *ssv; // ödüllü reklamlara gösterimden hemen önce verilir

static VAProxy *proxyFor(int32_t slot) {
    VAProxy *p = proxies[@(slot)];
    if (!p) { p = [VAProxy new]; p.slot = slot; proxies[@(slot)] = p; }
    return p;
}

static void reportConsent(NSError *err) {
    UMPConsentInformation *ci = UMPConsentInformation.sharedInstance;
    int32_t st = 0; // Rust numaraları: 1 gerekmiyor, 2 gerekli, 3 alındı
    switch (ci.consentStatus) {
        case UMPConsentStatusNotRequired: st = 1; break;
        case UMPConsentStatusRequired: st = 2; break;
        case UMPConsentStatusObtained: st = 3; break;
        default: st = 0;
    }
    int64_t flags = (ci.canRequestAds ? 1 : 0) | (ci.privacyOptionsRequirementStatus == UMPPrivacyOptionsRequirementStatusRequired ? 2 : 0);
    emit(K_CONSENT, -1, st, flags, err ? [NSString stringWithFormat:@"%ld: %@", (long)err.code, err.localizedDescription] : nil, nil);
}

static void startSdk(NSArray<NSString *> *testIds, int32_t childDirected, bool underAge) {
    if (!UMPConsentInformation.sharedInstance.canRequestAds || sdkStarted) return;
    sdkStarted = YES;
    GADRequestConfiguration *rc = GADMobileAds.sharedInstance.requestConfiguration;
    rc.testDeviceIdentifiers = testIds;
    // Eski TFCD/TFUA etiketleri 13.13'te kullanımdan kalktı ama çalışıyor ve olduğu gibi gönderilir.
    // ageRestrictedTreatment'a kendiliğinden eşleme yapılmaz (kaynak yok).
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
    // Yeni yaş işlemi verildiyse eski etiketler gönderilmez: Google ikisi birlikteyken önceliği belgelemiyor.
    BOOL legacy = ageTreatmentOpt < 0;
    if (legacy && childDirected >= 0) rc.tagForChildDirectedTreatment = @(childDirected == 1);
    if (legacy && underAge) rc.tagForUnderAgeOfConsent = @YES;
#pragma clang diagnostic pop
    if (ageTreatmentOpt >= 0) rc.ageRestrictedTreatment = ageTreatmentOpt == 1 ? GADAgeRestrictedTreatmentChild
        : ageTreatmentOpt == 2 ? GADAgeRestrictedTreatmentTeen : GADAgeRestrictedTreatmentUnspecified;
    NSDictionary<NSString *, GADMaxAdContentRating> *ratings = @{
        @"G": GADMaxAdContentRatingGeneral, @"PG": GADMaxAdContentRatingParentalGuidance,
        @"T": GADMaxAdContentRatingTeen, @"MA": GADMaxAdContentRatingMatureAudience };
    if (ratings[maxRatingOpt]) rc.maxAdContentRating = ratings[maxRatingOpt];
#if DEBUG
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
    long att = -1;
    if (@available(iOS 14, *)) att = (long)ATTrackingManager.trackingAuthorizationStatus;
    NSLog(@"VerisetAds istek ayarı: yaş=%ld derece=%@ tfcd=%@ tfua=%@ att=%ld", (long)rc.ageRestrictedTreatment, rc.maxAdContentRating,
          rc.tagForChildDirectedTreatment, rc.tagForUnderAgeOfConsent, att);
#pragma clang diagnostic pop
#endif
    [GADMobileAds.sharedInstance startWithCompletionHandler:^(GADInitializationStatus *status) {
        emit(K_INITIALIZED, -1, 0, 0, nil, nil);
    }];
}

/// Info.plist'te NSUserTrackingUsageDescription varsa ATT sorulur (yalnız ilk kez); sonra SDK başlar.
static void afterConsent(NSArray<NSString *> *testIds, int32_t childDirected, bool underAge) {
    if (@available(iOS 14, *)) {
        BOOL wants = [NSBundle.mainBundle objectForInfoDictionaryKey:@"NSUserTrackingUsageDescription"] != nil;
        if (wants && ATTrackingManager.trackingAuthorizationStatus == ATTrackingManagerAuthorizationStatusNotDetermined
            && UMPConsentInformation.sharedInstance.canRequestAds) {
            [ATTrackingManager requestTrackingAuthorizationWithCompletionHandler:^(ATTrackingManagerAuthorizationStatus s) {
                dispatch_async(dispatch_get_main_queue(), ^{ startSdk(testIds, childDirected, underAge); });
            }];
            return;
        }
    }
    startSdk(testIds, childDirected, underAge);
}

static NSArray<NSString *> *splitIds(const char *s) {
    NSMutableArray *out = [NSMutableArray array];
    for (NSString *p in [@(s ?: "") componentsSeparatedByString:@","]) {
        NSString *t = [p stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceCharacterSet];
        if (t.length) [out addObject:t];
    }
    return out;
}

void veriset_ads_ios_init(const char *test_ids, int32_t debug_geography, bool force_testing, bool under_age, int32_t child_directed,
                          int32_t age_treatment, const char *max_rating) {
    NSArray<NSString *> *ids = splitIds(test_ids);
    NSString *rating = @(max_rating ?: "");
    (void)force_testing; // iOS UMP'de karşılığı yok (Android'e özgü)
    dispatch_async(dispatch_get_main_queue(), ^{
        ageTreatmentOpt = age_treatment;
        maxRatingOpt = rating;
        if (!ready) { ready = [NSMutableDictionary new]; banners = [NSMutableDictionary new]; proxies = [NSMutableDictionary new]; }
        UMPRequestParameters *params = [UMPRequestParameters new];
        params.tagForUnderAgeOfConsent = under_age;
        UMPDebugSettings *dbg = [UMPDebugSettings new];
        dbg.testDeviceIdentifiers = ids;
        dbg.geography = debug_geography == 2 ? UMPDebugGeographyOther : (UMPDebugGeography)debug_geography;
        params.debugSettings = dbg;
        [UMPConsentInformation.sharedInstance requestConsentInfoUpdateWithParameters:params completionHandler:^(NSError *err) {
            if (err) { reportConsent(err); afterConsent(ids, child_directed, under_age); return; }
            [UMPConsentForm loadAndPresentIfRequiredFromViewController:topController() completionHandler:^(NSError *formErr) {
                reportConsent(formErr);
                afterConsent(ids, child_directed, under_age);
            }];
        }];
        // Önceki oturumdan izin varsa formu beklemeden başla (Google'ın önerdiği akış).
        startSdk(ids, child_directed, under_age);
    });
}

static void loaded(int32_t slot, id ad, NSError *err) {
    if (err || !ad) { emit(K_FAILED_LOAD, slot, (int32_t)err.code, 0, err.localizedDescription ?: @"boş yanıt", nil); return; }
    [ad setFullScreenContentDelegate:proxyFor(slot)];
    ready[@(slot)] = ad;
    emit(K_LOADED, slot, 0, 0, nil, nil);
}

static GADAdSize bannerSize(int32_t size) {
    switch (size) {
        case 1: return GADAdSizeBanner;
        case 2: return GADAdSizeMediumRectangle;
        case 3: return GADAdSizeLargeBanner;
        default: {
            UIViewController *vc = topController();
            CGFloat w = vc ? CGRectGetWidth(UIEdgeInsetsInsetRect(vc.view.bounds, vc.view.safeAreaInsets)) : UIScreen.mainScreen.bounds.size.width;
            return GADLargeAnchoredAdaptiveBannerAdSizeWithWidth(w);
        }
    }
}

/// Oyun penceresi henüz yoksa (motor pencereyi ilk karelerde açar) kısa aralıklarla bekler: en çok ~5 sn.
static void withController(int tries, void (^then)(UIViewController *vc)) {
    UIViewController *vc = topController();
    if (vc || tries <= 0) { then(vc); return; }
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 250 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ withController(tries - 1, then); });
}

void veriset_ads_ios_load(int32_t slot, int32_t format, const char *unit_c, int32_t position, int32_t size) {
    NSString *unit = @(unit_c ?: "");
    dispatch_async(dispatch_get_main_queue(), ^{
        GADRequest *req = [GADRequest request];
        switch (format) {
            case F_BANNER: {
                if (banners[@(slot)]) { [banners[@(slot)] loadRequest:req]; break; }
                withController(20, ^(UIViewController *vc) {
                    if (!vc) { emit(K_FAILED_LOAD, slot, -1, 0, @"rootViewController yok", nil); return; }
                    if (banners[@(slot)]) { [banners[@(slot)] loadRequest:req]; return; }
                    GADBannerView *b;
                    b = [[GADBannerView alloc] initWithAdSize:bannerSize(size)];
                    b.adUnitID = unit;
                    b.rootViewController = vc;
                    b.delegate = proxyFor(slot);
                    b.hidden = YES; // show görünür yapar
                    b.translatesAutoresizingMaskIntoConstraints = NO;
                    [vc.view addSubview:b];
                    UILayoutGuide *g = vc.view.safeAreaLayoutGuide;
                    [NSLayoutConstraint activateConstraints:@[
                        [b.centerXAnchor constraintEqualToAnchor:g.centerXAnchor],
                        position == 0 ? [b.topAnchor constraintEqualToAnchor:g.topAnchor] : [b.bottomAnchor constraintEqualToAnchor:g.bottomAnchor],
                    ]];
                    banners[@(slot)] = b;
                    [b loadRequest:req];
                });
                break;
            }
            case F_INTERSTITIAL:
                [GADInterstitialAd loadWithAdUnitID:unit request:req completionHandler:^(GADInterstitialAd *ad, NSError *e) { loaded(slot, ad, e); }];
                break;
            case F_REWARDED:
                [GADRewardedAd loadWithAdUnitID:unit request:req completionHandler:^(GADRewardedAd *ad, NSError *e) { loaded(slot, ad, e); }];
                break;
            case F_REWARDED_INTERSTITIAL:
                [GADRewardedInterstitialAd loadWithAdUnitID:unit request:req completionHandler:^(GADRewardedInterstitialAd *ad, NSError *e) { loaded(slot, ad, e); }];
                break;
            case F_APP_OPEN:
                [GADAppOpenAd loadWithAdUnitID:unit request:req completionHandler:^(GADAppOpenAd *ad, NSError *e) { loaded(slot, ad, e); }];
                break;
            default:
                emit(K_FAILED_LOAD, slot, -1, 0, @"bilinmeyen biçim", nil);
        }
    });
}

void veriset_ads_ios_show(int32_t slot) {
    dispatch_async(dispatch_get_main_queue(), ^{
        GADBannerView *b = banners[@(slot)];
        if (b) { b.hidden = NO; [b.superview bringSubviewToFront:b]; emit(K_SHOWN, slot, 0, 0, nil, nil); return; }
        id ad = ready[@(slot)];
        [ready removeObjectForKey:@(slot)]; // tam ekran reklam tek kullanımlık
        UIViewController *vc = topController();
        if (!ad || !vc) { emit(K_FAILED_SHOW, slot, -1, 0, ad ? @"rootViewController yok" : @"yüklü reklam yok", nil); return; }
        if ([ad isKindOfClass:GADRewardedAd.class]) {
            GADRewardedAd *r = ad;
            if (ssv) r.serverSideVerificationOptions = ssv;
            [r presentFromRootViewController:vc userDidEarnRewardHandler:^{
                emit(K_REWARD, slot, r.adReward.amount.intValue, 0, r.adReward.type, nil);
            }];
        } else if ([ad isKindOfClass:GADRewardedInterstitialAd.class]) {
            GADRewardedInterstitialAd *r = ad;
            if (ssv) r.serverSideVerificationOptions = ssv;
            [r presentFromRootViewController:vc userDidEarnRewardHandler:^{
                emit(K_REWARD, slot, r.adReward.amount.intValue, 0, r.adReward.type, nil);
            }];
        } else {
            [ad presentFromRootViewController:vc]; // GADInterstitialAd, GADAppOpenAd
        }
    });
}

void veriset_ads_ios_hide(int32_t slot) {
    dispatch_async(dispatch_get_main_queue(), ^{ banners[@(slot)].hidden = YES; });
}

void veriset_ads_ios_privacy_options(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        [UMPConsentForm presentPrivacyOptionsFormFromViewController:topController() completionHandler:^(NSError *err) {
            reportConsent(err);
            emit(K_PRIVACY_CLOSED, -1, (int32_t)err.code, 0, err.localizedDescription, nil);
        }];
    });
}

// ---- ses, ödül doğrulama, hata ayıklama ----

// SDK başladıktan sonra çağrılmalı (Rust çekirdeği bekletir).
void veriset_ads_ios_set_muted(bool muted) {
    dispatch_async(dispatch_get_main_queue(), ^{ GADMobileAds.sharedInstance.applicationMuted = muted; });
}

void veriset_ads_ios_set_volume(float volume) {
    dispatch_async(dispatch_get_main_queue(), ^{ GADMobileAds.sharedInstance.applicationVolume = volume; });
}

// Ödüllü reklamların sunucu doğrulamasına (SSV) gidecek kullanıcı kimliği ve özel veri; ikisi de boşsa gönderilmez.
void veriset_ads_ios_set_ssv(const char *user_id, const char *custom_data) {
    NSString *u = @(user_id ?: ""), *d = @(custom_data ?: "");
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!u.length && !d.length) { ssv = nil; return; }
        GADServerSideVerificationOptions *o = [GADServerSideVerificationOptions new];
        o.userIdentifier = u;
        o.customRewardString = d;
        ssv = o;
    });
}

// Google Ad Inspector; test cihazında açılır. Kapanınca K_INSPECTOR_CLOSED (hata varsa a = mesaj).
void veriset_ads_ios_ad_inspector(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        [GADMobileAds.sharedInstance presentAdInspectorFromViewController:topController() completionHandler:^(NSError *err) {
            emit(K_INSPECTOR_CLOSED, -1, (int32_t)err.code, 0, err.localizedDescription, nil);
        }];
    });
}

// Önceki ekran (ör. Ad Inspector) hâlâ kapanıyorsa sunum reddedilir: 0,15 sn aralıkla `tries` kez yeniden dener.
static void presentWhenFree(UIViewController *v, int tries) {
    UIViewController *top = topController();
    BOOL busy = !top || top.isBeingDismissed || top.isBeingPresented || top.presentedViewController != nil;
    if (!busy) { [top presentViewController:v animated:YES completion:nil]; return; }
    if (tries <= 0) { NSLog(@"VerisetAds: ekran meşgul, sunulamadı: %@", NSStringFromClass(v.class)); return; }
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(0.15 * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{ presentWhenFree(v, tries - 1); });
}

// Google'ın reklam birimi hata ayıklama menüsü.
void veriset_ads_ios_debug_menu(const char *unit_c) {
    NSString *unit = @(unit_c ?: "");
    dispatch_async(dispatch_get_main_queue(), ^{
        presentWhenFree([GADDebugOptionsViewController debugOptionsViewControllerWithAdUnitID:unit], 20);
    });
}

// İzin durumunu siler (yalnız test için): sonraki açılışta form yeniden sorulur.
void veriset_ads_ios_reset_consent(void) {
    dispatch_async(dispatch_get_main_queue(), ^{ [UMPConsentInformation.sharedInstance reset]; });
}
