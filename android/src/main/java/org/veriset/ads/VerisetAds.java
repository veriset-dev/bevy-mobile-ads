package org.veriset.ads;

import android.app.Activity;
import android.app.Application;
import android.os.Bundle;
import android.os.Build;
import android.util.DisplayMetrics;
import android.util.Log;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.widget.FrameLayout;

import com.google.android.gms.ads.AdError;
import com.google.android.gms.ads.AdListener;
import com.google.android.gms.ads.AdRequest;
import com.google.android.gms.ads.AdSize;
import com.google.android.gms.ads.AdValue;
import com.google.android.gms.ads.AdView;
import com.google.android.gms.ads.AgeRestrictedTreatment;
import com.google.android.gms.ads.FullScreenContentCallback;
import com.google.android.gms.ads.LoadAdError;
import com.google.android.gms.ads.MobileAds;
import com.google.android.gms.ads.RequestConfiguration;
import com.google.android.gms.ads.appopen.AppOpenAd;
import com.google.android.gms.ads.interstitial.InterstitialAd;
import com.google.android.gms.ads.interstitial.InterstitialAdLoadCallback;
import com.google.android.gms.ads.rewarded.RewardedAd;
import com.google.android.gms.ads.rewarded.RewardedAdLoadCallback;
import com.google.android.gms.ads.rewarded.ServerSideVerificationOptions;
import com.google.android.gms.ads.rewardedinterstitial.RewardedInterstitialAd;
import com.google.android.gms.ads.rewardedinterstitial.RewardedInterstitialAdLoadCallback;
import com.google.android.ump.ConsentDebugSettings;
import com.google.android.ump.ConsentInformation;
import com.google.android.ump.ConsentRequestParameters;
import com.google.android.ump.FormError;
import com.google.android.ump.UserMessagingPlatform;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Bevy Mobile Ads Android köprüsü: Rust (bevy_mobile_ads crate) bu sınıfı JNI ile çağırır, sonuçlar nativeOnEvent ile döner.
 * Bütün SDK çağrıları UI iş parçacığında yapılır; durum (ads, banners) yalnız UI iş parçacığından değişir.
 * Olay ve biçim numaraları Rust'taki backend::kind ve AdFormat ile ortaktır.
 */
public final class VerisetAds {
    private static final String TAG = "VerisetAds";

    static final int CONSENT = 0, INITIALIZED = 1, LOADED = 2, FAILED_LOAD = 3, SHOWN = 4, FAILED_SHOW = 5,
            IMPRESSION = 6, CLICKED = 7, DISMISSED = 8, REWARD = 9, PAID = 10, PRIVACY_CLOSED = 11, INSPECTOR_CLOSED = 12;
    static final int BANNER = 0, INTERSTITIAL = 1, REWARDED = 2, REWARDED_INTERSTITIAL = 3, APP_OPEN = 4;

    /** Rust kaydeder (RegisterNatives). */
    private static native void nativeOnEvent(int kind, int slot, int code, long value, String a, String b);

    private static Activity activity;
    private static ConsentInformation consent;
    private static final AtomicBoolean sdkStarted = new AtomicBoolean();
    private static volatile boolean sdkReady;
    private static final Map<Integer, Object> ready = new HashMap<>();
    private static final Map<Integer, AdView> banners = new HashMap<>();
    private static FrameLayout bannerLayer;
    private static boolean lifecycleHooked;
    private static volatile int ageTreatmentOpt = -1;  // -1 verilmedi, 0 belirtilmedi, 1 çocuk, 2 genç
    private static volatile String maxRatingOpt = "";  // "" belirtilmedi, G / PG / T / MA
    private static volatile ServerSideVerificationOptions ssv; // ödüllü reklamlara gösterimden hemen önce verilir

    private VerisetAds() {}

    private static void emit(int kind, int slot, int code, long value, String a, String b) {
        try {
            nativeOnEvent(kind, slot, code, value, a, b);
        } catch (UnsatisfiedLinkError e) {
            Log.e(TAG, "nativeOnEvent kayıtlı değil (Rust tarafı yüklenmedi?)", e);
        }
    }

    // ---- izin (UMP) + SDK başlatma ----

    public static void init(Activity a, String testIds, int debugGeography, boolean forceTesting, boolean underAge, int childDirected,
                            int ageTreatment, String maxRating) {
        ageTreatmentOpt = ageTreatment;
        maxRatingOpt = maxRating;
        if (activity == null) activity = a;
        a.runOnUiThread(() -> {
            // Geri tuşuyla çıkıp yeniden açılış: süreç (ve bu statikler) yaşar, Activity yenidir. Eski görünümler ölü
            // Activity'ye bağlı; yeni Rust çekirdeği de boş başlar.
            if (activity != a) {
                for (AdView v : banners.values()) v.destroy();
                banners.clear();
                ready.clear();
                bannerLayer = null;
                activity = a;
            }
            hookLifecycle(a);
            List<String> ids = split(testIds);
            ConsentDebugSettings.Builder dbg = new ConsentDebugSettings.Builder(a);
            for (String id : ids) dbg.addTestDeviceHashedId(id);
            int geo = geography(debugGeography);
            if (geo != ConsentDebugSettings.DebugGeography.DEBUG_GEOGRAPHY_DISABLED) dbg.setDebugGeography(geo);
            if (forceTesting) dbg.setForceTesting(true);
            ConsentRequestParameters params = new ConsentRequestParameters.Builder()
                    .setTagForUnderAgeOfConsent(underAge)
                    .setConsentDebugSettings(dbg.build())
                    .build();
            consent = UserMessagingPlatform.getConsentInformation(a);
            consent.requestConsentInfoUpdate(a, params,
                    () -> UserMessagingPlatform.loadAndShowConsentFormIfRequired(a, err -> {
                        reportConsent(err);
                        startSdk(a, ids, childDirected, underAge);
                    }),
                    err -> {
                        reportConsent(err);
                        startSdk(a, ids, childDirected, underAge);
                    });
            // Önceki oturumdan izin varsa formu beklemeden başla (Google'ın önerdiği akış).
            startSdk(a, ids, childDirected, underAge);
        });
    }

    @SuppressWarnings("deprecation")
    private static void startSdk(Activity a, List<String> testIds, int childDirected, boolean underAge) {
        if (consent == null || !consent.canRequestAds()) return;
        if (!sdkStarted.compareAndSet(false, true)) {
            if (sdkReady) emit(INITIALIZED, -1, 0, 0, null, null); // yeniden açılışta yeni çekirdeğe haber ver
            return;
        }
        RequestConfiguration.Builder rc = new RequestConfiguration.Builder().setTestDeviceIds(testIds);
        // Eski TFCD/TFUA etiketleri 25.6'da kullanımdan kalktı ama çalışıyor ve olduğu gibi gönderilir.
        // ageRestrictedTreatment'a kendiliğinden eşleme yapılmaz (kaynak yok).
        // Yeni yaş işlemi verildiyse eski etiketler gönderilmez: Google ikisi birlikteyken önceliği belgelemiyor.
        boolean legacy = ageTreatmentOpt < 0;
        if (legacy && childDirected >= 0) rc.setTagForChildDirectedTreatment(childDirected == 1
                ? RequestConfiguration.TAG_FOR_CHILD_DIRECTED_TREATMENT_TRUE
                : RequestConfiguration.TAG_FOR_CHILD_DIRECTED_TREATMENT_FALSE);
        if (legacy && underAge) rc.setTagForUnderAgeOfConsent(RequestConfiguration.TAG_FOR_UNDER_AGE_OF_CONSENT_TRUE);
        if (ageTreatmentOpt >= 0) rc.setAgeRestrictedTreatment(ageTreatmentOpt == 1 ? AgeRestrictedTreatment.CHILD
                : ageTreatmentOpt == 2 ? AgeRestrictedTreatment.TEEN : AgeRestrictedTreatment.UNSPECIFIED);
        if (!maxRatingOpt.isEmpty()) rc.setMaxAdContentRating(maxRatingOpt);
        MobileAds.setRequestConfiguration(rc.build());
        RequestConfiguration now = MobileAds.getRequestConfiguration();
        Log.d(TAG, "istek ayarı: yaş=" + now.getAgeRestrictedTreatment() + " derece=" + now.getMaxAdContentRating()
                + " tfcd=" + now.getTagForChildDirectedTreatment() + " tfua=" + now.getTagForUnderAgeOfConsent());
        // initialize ana iş parçacığını bekletmesin diye arka planda (Google örneği)
        new Thread(() -> MobileAds.initialize(a, status -> { sdkReady = true; emit(INITIALIZED, -1, 0, 0, null, null); }), "VerisetAdsInit").start();
    }

    private static void reportConsent(FormError err) {
        if (consent == null) return;
        int status;
        switch (consent.getConsentStatus()) {
            case ConsentInformation.ConsentStatus.NOT_REQUIRED: status = 1; break;
            case ConsentInformation.ConsentStatus.REQUIRED: status = 2; break;
            case ConsentInformation.ConsentStatus.OBTAINED: status = 3; break;
            default: status = 0;
        }
        long flags = (consent.canRequestAds() ? 1 : 0)
                | (consent.getPrivacyOptionsRequirementStatus() == ConsentInformation.PrivacyOptionsRequirementStatus.REQUIRED ? 2 : 0);
        emit(CONSENT, -1, status, flags, err == null ? null : err.getErrorCode() + ": " + err.getMessage(), null);
    }

    public static void showPrivacyOptions() {
        Activity a = activity;
        if (a == null) return;
        a.runOnUiThread(() -> UserMessagingPlatform.showPrivacyOptionsForm(a, err -> {
            reportConsent(err);
            emit(PRIVACY_CLOSED, -1, err == null ? 0 : err.getErrorCode(), 0, err == null ? null : err.getMessage(), null);
        }));
    }

    // ---- ses, ödül doğrulama, hata ayıklama ----

    /** SDK başladıktan sonra çağrılmalı (Rust çekirdeği bekletir). */
    public static void setAppMuted(boolean muted) { MobileAds.setAppMuted(muted); Log.d(TAG, "reklam sesi kapalı=" + muted); }

    /** 0..1; SDK başladıktan sonra çağrılmalı. */
    public static void setAppVolume(float volume) { MobileAds.setAppVolume(volume); Log.d(TAG, "reklam ses düzeyi=" + volume); }

    /** Ödüllü reklamların sunucu doğrulamasına (SSV) gidecek kullanıcı kimliği ve özel veri; null/boş: gönderilmez. */
    public static void setServerSideVerification(String userId, String customData) {
        boolean none = (userId == null || userId.isEmpty()) && (customData == null || customData.isEmpty());
        ssv = none ? null : new ServerSideVerificationOptions.Builder()
                .setUserId(userId == null ? "" : userId).setCustomData(customData == null ? "" : customData).build();
    }

    /** Google Ad Inspector; test cihazında açılır. Kapanınca INSPECTOR_CLOSED (hata varsa a = mesaj). */
    public static void openAdInspector() {
        Activity a = activity;
        if (a == null) return;
        a.runOnUiThread(() -> MobileAds.openAdInspector(a, err ->
                emit(INSPECTOR_CLOSED, -1, err == null ? 0 : err.getCode(), 0, err == null ? null : err.getMessage(), null)));
    }

    /** Google'ın reklam birimi hata ayıklama menüsü. */
    public static void openDebugMenu(String unit) {
        Activity a = activity;
        if (a == null) return;
        a.runOnUiThread(() -> MobileAds.openDebugMenu(a, unit));
    }

    /** İzin durumunu siler (yalnız test için): sonraki açılışta form yeniden sorulur. */
    public static void resetConsent() {
        Activity a = activity;
        if (a == null) return;
        UserMessagingPlatform.getConsentInformation(a).reset();
        Log.d(TAG, "izin sıfırlandı");
    }

    // ---- yükleme / gösterme ----

    public static void load(int slot, int format, String unit, int position, int size) {
        Activity a = activity;
        if (a == null) return;
        a.runOnUiThread(() -> {
            AdRequest req = new AdRequest.Builder().build();
            switch (format) {
                case BANNER:
                    loadBanner(a, slot, unit, position, size, req);
                    break;
                case INTERSTITIAL:
                    InterstitialAd.load(a, unit, req, new InterstitialAdLoadCallback() {
                        @Override public void onAdLoaded(InterstitialAd ad) {
                            ad.setFullScreenContentCallback(fullscreen(slot));
                            ad.setOnPaidEventListener(v -> paid(slot, v));
                            loaded(slot, ad);
                        }
                        @Override public void onAdFailedToLoad(LoadAdError e) { failedLoad(slot, e); }
                    });
                    break;
                case REWARDED:
                    RewardedAd.load(a, unit, req, new RewardedAdLoadCallback() {
                        @Override public void onAdLoaded(RewardedAd ad) {
                            ad.setFullScreenContentCallback(fullscreen(slot));
                            ad.setOnPaidEventListener(v -> paid(slot, v));
                            loaded(slot, ad);
                        }
                        @Override public void onAdFailedToLoad(LoadAdError e) { failedLoad(slot, e); }
                    });
                    break;
                case REWARDED_INTERSTITIAL:
                    RewardedInterstitialAd.load(a, unit, req, new RewardedInterstitialAdLoadCallback() {
                        @Override public void onAdLoaded(RewardedInterstitialAd ad) {
                            ad.setFullScreenContentCallback(fullscreen(slot));
                            ad.setOnPaidEventListener(v -> paid(slot, v));
                            loaded(slot, ad);
                        }
                        @Override public void onAdFailedToLoad(LoadAdError e) { failedLoad(slot, e); }
                    });
                    break;
                case APP_OPEN:
                    AppOpenAd.load(a, unit, req, new AppOpenAd.AppOpenAdLoadCallback() {
                        @Override public void onAdLoaded(AppOpenAd ad) {
                            ad.setFullScreenContentCallback(fullscreen(slot));
                            ad.setOnPaidEventListener(v -> paid(slot, v));
                            loaded(slot, ad);
                        }
                        @Override public void onAdFailedToLoad(LoadAdError e) { failedLoad(slot, e); }
                    });
                    break;
                default:
                    emit(FAILED_LOAD, slot, -1, 0, "bilinmeyen biçim " + format, null);
            }
        });
    }

    public static void show(int slot) {
        Activity a = activity;
        if (a == null) return;
        a.runOnUiThread(() -> {
            AdView banner = banners.get(slot);
            if (banner != null) {
                banner.setVisibility(View.VISIBLE);
                emit(SHOWN, slot, 0, 0, null, null);
                return;
            }
            Object ad = ready.remove(slot); // tam ekran reklam tek kullanımlık
            if (ad instanceof InterstitialAd) {
                ((InterstitialAd) ad).show(a);
            } else if (ad instanceof RewardedAd) {
                if (ssv != null) ((RewardedAd) ad).setServerSideVerificationOptions(ssv);
                ((RewardedAd) ad).show(a, item -> emit(REWARD, slot, item.getAmount(), 0, item.getType(), null));
            } else if (ad instanceof RewardedInterstitialAd) {
                if (ssv != null) ((RewardedInterstitialAd) ad).setServerSideVerificationOptions(ssv);
                ((RewardedInterstitialAd) ad).show(a, item -> emit(REWARD, slot, item.getAmount(), 0, item.getType(), null));
            } else if (ad instanceof AppOpenAd) {
                ((AppOpenAd) ad).show(a);
            } else {
                emit(FAILED_SHOW, slot, -1, 0, "yüklü reklam yok", null);
            }
        });
    }

    public static void hide(int slot) {
        Activity a = activity;
        if (a == null) return;
        a.runOnUiThread(() -> {
            AdView v = banners.get(slot);
            if (v != null) v.setVisibility(View.GONE);
        });
    }

    private static void loaded(int slot, Object ad) {
        ready.put(slot, ad);
        emit(LOADED, slot, 0, 0, null, null);
    }

    private static void failedLoad(int slot, LoadAdError e) {
        emit(FAILED_LOAD, slot, e.getCode(), 0, e.getMessage(), null);
    }

    private static void paid(int slot, AdValue v) {
        emit(PAID, slot, v.getPrecisionType(), v.getValueMicros(), v.getCurrencyCode(), null);
    }

    private static FullScreenContentCallback fullscreen(int slot) {
        return new FullScreenContentCallback() {
            @Override public void onAdShowedFullScreenContent() { emit(SHOWN, slot, 0, 0, null, null); }
            @Override public void onAdDismissedFullScreenContent() { emit(DISMISSED, slot, 0, 0, null, null); }
            @Override public void onAdFailedToShowFullScreenContent(AdError e) { emit(FAILED_SHOW, slot, e.getCode(), 0, e.getMessage(), null); }
            @Override public void onAdImpression() { emit(IMPRESSION, slot, 0, 0, null, null); }
            @Override public void onAdClicked() { emit(CLICKED, slot, 0, 0, null, null); }
        };
    }

    // ---- afiş ----

    private static void loadBanner(Activity a, int slot, String unit, int position, int size, AdRequest req) {
        AdView v = banners.get(slot);
        if (v == null) {
            v = new AdView(a);
            v.setAdUnitId(unit);
            v.setAdSize(bannerSize(a, size));
            v.setVisibility(View.GONE); // show() görünür yapar
            v.setAdListener(new AdListener() {
                // code = afiş yüksekliği (dp ≈ Bevy mantıksal pikseli): oyun arayüzünü afişin üstünde tutsun
                @Override public void onAdLoaded() { emit(LOADED, slot, bannerHeightDp(slot), 0, null, null); }
                @Override public void onAdFailedToLoad(LoadAdError e) { failedLoad(slot, e); }
                @Override public void onAdImpression() { emit(IMPRESSION, slot, 0, 0, null, null); }
                @Override public void onAdClicked() { emit(CLICKED, slot, 0, 0, null, null); }
            });
            v.setOnPaidEventListener(val -> paid(slot, val));
            int gravity = (position == 0 ? Gravity.TOP : Gravity.BOTTOM) | Gravity.CENTER_HORIZONTAL;
            layer(a).addView(v, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, gravity));
            banners.put(slot, v);
        }
        v.loadAd(req);
    }

    /**
     * Oyun yüzeyinin üstünde, dokunmayı geçiren saydam katman. Kenardan kenara pencerede afiş sistem çubuklarının ve
     * çentiğin altına girmesin diye iç boşluk alır. GameActivity (Bevy varsayılanı) gerekir: NativeActivity pencere
     * yüzeyini kendisi çizdiği için görünüm katmanı görünmez (tam ekran reklamlar orada da çalışır).
     */
    private static FrameLayout layer(Activity a) {
        if (bannerLayer != null) return bannerLayer;
        if (a instanceof android.app.NativeActivity) {
            Log.w(TAG, "NativeActivity: afiş görünmez, GameActivity kullanın (tam ekran reklamlar çalışır)");
        }
        bannerLayer = new FrameLayout(a);
        bannerLayer.setOnApplyWindowInsetsListener((view, ins) -> {
            int l, t, r, b;
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets i = ins.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                l = i.left; t = i.top; r = i.right; b = i.bottom;
            } else {
                l = ins.getSystemWindowInsetLeft(); t = ins.getSystemWindowInsetTop();
                r = ins.getSystemWindowInsetRight(); b = ins.getSystemWindowInsetBottom();
            }
            view.setPadding(l, t, r, b);
            return ins;
        });
        a.addContentView(bannerLayer, new ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        bannerLayer.requestApplyInsets();
        return bannerLayer;
    }

    private static AdSize bannerSize(Activity a, int size) {
        switch (size) {
            case 1: return AdSize.BANNER;
            case 2: return AdSize.MEDIUM_RECTANGLE;
            case 3: return AdSize.LARGE_BANNER;
            default:
                DisplayMetrics dm = a.getResources().getDisplayMetrics();
                // iOS ile aynı aile: büyük sabitlenmiş uyarlanabilir afiş
                return AdSize.getLargeAnchoredAdaptiveBannerAdSize(a, (int) (dm.widthPixels / dm.density));
        }
    }

    private static int bannerHeightDp(int slot) {
        AdView v = banners.get(slot);
        AdSize s = v == null ? null : v.getAdSize();
        if (s == null || activity == null) return 0;
        return Math.round(s.getHeightInPixels(activity) / activity.getResources().getDisplayMetrics().density);
    }

    /**
     * Uygulama arka plana geçince afişler duraklar (yenileme ve video durur, pil/veri harcamaz), dönünce sürer
     * (Google'ın AdView önerisi). Activity yok olunca afişler serbest bırakılır. Yalnız UI iş parçacığında çağrılır.
     */
    private static void hookLifecycle(Activity a) {
        if (lifecycleHooked) return;
        lifecycleHooked = true;
        a.getApplication().registerActivityLifecycleCallbacks(new Application.ActivityLifecycleCallbacks() {
            @Override public void onActivityPaused(Activity act) {
                if (act != activity) return;
                for (AdView v : banners.values()) v.pause();
                if (!banners.isEmpty()) Log.d(TAG, "afişler duraklatıldı");
            }
            @Override public void onActivityResumed(Activity act) {
                if (act != activity) return;
                for (AdView v : banners.values()) v.resume();
                if (!banners.isEmpty()) Log.d(TAG, "afişler sürdürüldü");
            }
            @Override public void onActivityDestroyed(Activity act) {
                if (act != activity) return;
                for (AdView v : banners.values()) v.destroy();
                banners.clear();
                bannerLayer = null;
            }
            @Override public void onActivityCreated(Activity act, Bundle b) {}
            @Override public void onActivityStarted(Activity act) {}
            @Override public void onActivityStopped(Activity act) {}
            @Override public void onActivitySaveInstanceState(Activity act, Bundle b) {}
        });
    }

    // ---- yardımcılar ----

    private static int geography(int g) {
        switch (g) {
            case 1: return ConsentDebugSettings.DebugGeography.DEBUG_GEOGRAPHY_EEA;
            case 2: return ConsentDebugSettings.DebugGeography.DEBUG_GEOGRAPHY_NOT_EEA;
            case 3: return ConsentDebugSettings.DebugGeography.DEBUG_GEOGRAPHY_REGULATED_US_STATE;
            case 4: return ConsentDebugSettings.DebugGeography.DEBUG_GEOGRAPHY_OTHER;
            default: return ConsentDebugSettings.DebugGeography.DEBUG_GEOGRAPHY_DISABLED;
        }
    }

    private static List<String> split(String s) {
        List<String> out = new ArrayList<>();
        if (s == null) return out;
        for (String p : s.split(",")) if (!p.trim().isEmpty()) out.add(p.trim());
        return out;
    }
}
