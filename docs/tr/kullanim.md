# Kullanım kılavuzu

[English](../usage.md) · **Türkçe**

Bu sayfa Bevy Mobile Ads'in oyun içindeki kullanımını anlatır. Platform kurulumu için [Android](kurulum-android.md) ve [iOS](kurulum-ios.md) sayfalarına bakın.

- [Temel kavramlar](#temel-kavramlar)
- [Yuvaları tanımlama](#yuvaları-tanımlama)
- [Eklenti ayarları](#eklenti-ayarları)
- [İstekler](#istekler)
- [Durum okuma](#durum-okuma)
- [Olaylar](#olaylar)
- [İzin (UMP)](#izin-ump)
- [Afiş yerleşimi](#afiş-yerleşimi)
- [Yaş ve içerik ayarları](#yaş-ve-içerik-ayarları)
- [Reklam sesi](#reklam-sesi)
- [Test modu ve test cihazları](#test-modu-ve-test-cihazları)
- [Hata ayıklama araçları](#hata-ayıklama-araçları)
- [Motorsuz kullanım](#motorsuz-kullanım)
- [Birim testleri](#birim-testleri)

## Temel kavramlar

| Kavram | Açıklama |
|---|---|
| **Yuva** (`AdSlot`) | Oyunun reklam gösterdiği bir yer. Adı oyun seçer; her yuvanın bir biçimi ve iki platformluk bir reklam birimi vardır. |
| **Reklam birimi** (`AdUnit`) | AdMob'da oluşturulan birimin kimliği (`ca-app-pub-…/…`), Android ve iOS için ayrı. |
| **Çekirdek** (`AdsCore`) | Yuva durumlarını, izin kapısını ve yeniden yüklemeyi yöneten motor bağımsız nesne. |
| **Eklenti** (`AdsPlugin`) | Çekirdeği Bevy kaynağı (`Ads`) yapar, olayları her karenin başında `AdEvent` mesajı olarak yayar. |

Akış her zaman aynıdır: **izin → SDK başlatma → yükleme → gösterim → olaylar**. Oyun yalnız istek gönderir ve olayları okur; sıralamayı çekirdek yönetir.

## Yuvaları tanımlama

```rust
use bevy_mobile_ads::prelude::*;

let yuvalar = [
    // Ödüllü: SDK hazır olur olmaz yüklenir, her gösterimden sonra yenisi yüklenir.
    AdSlot::rewarded("odul", AdUnit::new("ca-app-pub-…/android", "ca-app-pub-…/ios")).preload().auto_reload(),
    // Geçiş: bölüm sonlarında.
    AdSlot::interstitial("bolum_sonu", AdUnit::new("ca-app-pub-…/android", "ca-app-pub-…/ios")).preload().auto_reload(),
    // Afiş: menünün altında, standart 320×50 boyutta.
    AdSlot::banner("menu", AdUnit::new("ca-app-pub-…/android", "ca-app-pub-…/ios"), BannerPosition::Bottom).size(BannerSize::Standard),
];
```

| Kurucu | Biçim |
|---|---|
| `AdSlot::banner(ad, birim, konum)` | Afiş. Konum `Top` ya da `Bottom`. |
| `AdSlot::interstitial(ad, birim)` | Geçiş |
| `AdSlot::rewarded(ad, birim)` | Ödüllü |
| `AdSlot::rewarded_interstitial(ad, birim)` | Ödüllü geçiş |
| `AdSlot::app_open(ad, birim)` | Uygulama açılış |

| Değiştirici | Etkisi |
|---|---|
| `.preload()` | SDK başlar başlamaz yükle. |
| `.auto_reload()` | Tam ekran reklam kapandıktan sonra sıradakini yükle. Yükleme başarısız olursa 2, 4, 8 … 64 saniye arayla yeniden dene. |
| `.size(BannerSize)` | Afiş boyutu: `Adaptive` (varsayılan, Google'ın önerdiği sabitlenmiş uyarlanabilir afiş), `Standard` (320×50), `MediumRectangle` (300×250), `Large` (320×100). |

Tam ekran reklamlar tek kullanımlıktır: gösterilen reklam yeniden gösterilemez. `.auto_reload()` verilmezse sonraki gösterim için `load` ya da `show` çağrılmalıdır.

## Eklenti ayarları

```rust
use bevy_mobile_ads::prelude::*;

let eklenti = AdsPlugin::new([/* yuvalar */])
    .with_test_mode(false)                                   // yayın derlemesi: gerçek birimler
    .with_test_devices(["<test cihazı kimliği>"])          // ekibin telefonları
    .with_age_treatment(AgeTreatment::Child)
    .with_max_ad_content_rating(ContentRating::General);
```

| Yöntem | Varsayılan | Açıklama |
|---|---|---|
| `with_test_mode(bool)` | Hata ayıklama derlemesinde `true` | Açıkken her yuva Google'ın herkese açık test birimini kullanır. |
| `with_test_devices(ids)` | Boş | Gerçek birimlerde test reklamı alacak cihazlar. Android'de SDK kimliği ilk istekte logcat'e yazar; iOS'ta yazmayabilir, kimlik cihazın reklam kimliğidir (IDFA, ATT izni gerekir). |
| `with_debug_geography(DebugGeography)` | `Disabled` | İzin formunu AB dışında denemek için (`Eea`, `NotEea`, `RegulatedUsState`, `Other`). Yalnız test cihazlarında geçerlidir. |
| `with_age_treatment(AgeTreatment)` | Gönderilmez | `Child` ya da `Teen`. Google'ın yeni yaş ayarı. |
| `with_max_ad_content_rating(ContentRating)` | Google varsayılanı | `General` (G), `ParentalGuidance` (PG), `Teen` (T), `MatureAudience` (MA). |
| `with_under_age_of_consent(bool)` | `false` | İzin yaşı altı (TFUA). |
| `with_child_directed(bool)` | Gönderilmez | Eski TFCD etiketi; kullanımdan kaldırıldı, yerine `with_age_treatment(AgeTreatment::Child)`. |

`DebugGeography` `prelude` içinde değildir; `use bevy_mobile_ads::DebugGeography;` ile alın. Bütün ayarlar `AdsConfig` yapısında da alanlar olarak bulunur; `AdsPlugin::from_config(cfg)` hazır bir ayarı alır.

## İstekler

Bevy'de istekler `AdsCtl` sistem parametresiyle gönderilir:

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn devam_teklifi(mut ads: AdsCtl) {
    if ads.is_ready("odul") {
        ads.show("odul");
    }
}
```

| İstek | Davranış |
|---|---|
| `load(ad)` | Yuvayı yükler. Zaten yüklü, yükleniyor ya da gösteriliyorsa bir şey yapmaz. SDK henüz başlamadıysa istek bekletilir ve başlayınca gönderilir. |
| `show(ad)` | Hazırsa hemen gösterir; değilse yükler ve yüklenince gösterir. Afişte afişi görünür yapar. |
| `show_if_ready(ad) -> bool` | Yalnız hazırsa gösterir. Başka bir tam ekran reklam açıkken göstermez. Gösterdiyse `true` döner. |
| `hide(ad)` | Afişi gizler; afiş yüklü kalır ve `show` ile yeniden görünür. Tam ekran reklamlarda etkisizdir. |
| `show_privacy_options()` | UMP gizlilik seçenekleri formunu açar. |

`show` ile istenen bir reklamın yüklemesi başarısız olursa bekleyen gösterim iptal edilir. Böylece geç dolan bir reklam, oyuncu başka bir ekrana geçtikten sonra beklenmedik bir anda açılmaz.

**Öneri:** Ödüllü reklam düğmesini yalnız `is_ready` doğruyken gösterin. Oyuncu düğmeye bastığında reklam hemen açılır ve "yükleniyor" beklemesi olmaz.

## Durum okuma

Bevy'de `Res<Ads>` (ya da `AdsCtl`) üzerinden:

| Sorgu | Dönen |
|---|---|
| `is_ready(ad)` | Yuva gösterime hazır mı |
| `state(ad)` | `SlotState::Empty`, `Loading`, `Ready`, `Showing`, `Failed` |
| `is_banner_visible(ad)` | Afiş görünür mü |
| `banner_height(ad)` | Görünen afişin yüksekliği, mantıksal pikselle (Android dp, iOS pt); gizliyse 0 |
| `is_fullscreen_showing()` | Tam ekran reklam açık mı |
| `consent()` | `ConsentInfo`: izin durumu, reklam istenebilir mi, gizlilik düğmesi gerekli mi |
| `is_initialized()` | Mobile Ads SDK başladı mı |

Oyunu tam ekran reklam sırasında durdurmak için hazır koşul:

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn oyun() {}

fn kur(app: &mut App) {
    app.add_systems(Update, oyun.run_if(not(fullscreen_ad_showing)));
}
```

## Olaylar

`AdEvent` mesajları her karenin başında (`First` takımı) yayılır. `slot` alanı yuvanın adıdır.

| Olay | Ne zaman |
|---|---|
| `ConsentChanged(ConsentInfo)` | İzin durumu öğrenildi ya da değişti |
| `Initialized` | Mobile Ads SDK başladı; bekleyen yüklemeler gönderildi |
| `Loaded { slot }` | Reklam yüklendi |
| `FailedToLoad { slot, error }` | Yükleme başarısız (`error.code`, `error.message` SDK'dan gelir) |
| `Shown { slot }` | Reklam ekranda |
| `FailedToShow { slot, error }` | Gösterim başarısız |
| `Impression { slot }` | Gösterim sayıldı |
| `Clicked { slot }` | Reklama tıklandı |
| `Dismissed { slot }` | Tam ekran reklam kapandı |
| `RewardEarned { slot, reward }` | Oyuncu ödülü hak etti (`reward.kind`, `reward.amount`: AdMob'da birime girilen değerler) |
| `Paid { slot, value }` | Gösterim başı gelir; değer `value.micros / 1_000_000` para birimi (`value.currency`) |
| `PrivacyOptionsClosed { error }` | Gizlilik seçenekleri formu kapandı |
| `AdInspectorClosed { error }` | Ad Inspector kapandı; açılamadıysa hata içerir |

> **Önemli:** İstemcideki `RewardEarned` olayı arayüz içindir. Satın alınabilir değeri olan ödüller (oyun parası, sıralama) sunucuda doğrulanmalıdır: [Ödül doğrulama (SSV)](odul-dogrulama.md).

## İzin (UMP)

Eklenti açılışta Google'ın izin akışını kendisi başlatır:

1. UMP izin bilgisini günceller; gerekiyorsa (ör. AB ve Birleşik Krallık) izin formunu gösterir.
2. iOS'ta `Info.plist` içinde `NSUserTrackingUsageDescription` varsa, izin formundan sonra uygulama takip izni (ATT) sorulur.
3. Reklam istenebilir hale gelince Mobile Ads SDK başlatılır ve `Initialized` olayı gelir.

İzin yokken hiçbir reklam isteği gönderilmez. İlk açılışta cihaz çevrimdışıysa izin bilgisi alınamaz; çekirdek bunu 16, 32 ve sonra 64 saniye arayla kendiliğinden yeniden dener.

**Gizlilik düğmesi:** AB ve Birleşik Krallık'ta oyuncunun iznini sonradan değiştirebilmesi zorunludur. `ads.consent().privacy_options_required` doğruysa ayarlar ekranında bir "Gizlilik seçenekleri" düğmesi gösterin ve `ads.show_privacy_options()` çağırın.

İzin formu AdMob panelinde **Gizlilik ve mesajlaşma** bölümünde bir GDPR mesajı yayımlandığında görünür. Mesaj yoksa UMP hata döner, ancak reklam istenebilir durumda kalır ([sorun giderme](sorun-giderme.md#izin-formu-hata-3-ya-da-4-dönüyor)).

## Afiş yerleşimi

Alt afiş güvenli alanın alt kenarına (sistem çubuğunun hemen üstüne), üst afiş üst kenarına (durum çubuğunun hemen altına) yerleşir. Oyunun arayüzü afişin altında kalmamalıdır:

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn alt_bosluk(ads: Res<Ads>) -> f32 {
    ads.banner_height("menu") // + oyunun kendi güvenli alan boşluğu
}
```

- Varsayılan `BannerSize::Adaptive`, telefonda yaklaşık 120–130 mantıksal piksel yer tutar. Daha küçük afiş için `.size(BannerSize::Standard)` (50 px) kullanın.
- Android'de oyun arka plana geçtiğinde ya da üstüne tam ekran reklam açıldığında afiş kendiliğinden duraklatılır (`pause`) ve dönüşte sürdürülür (`resume`). Oyunun bir şey yapması gerekmez. iOS SDK'sında afiş için duraklatma API'si yoktur.
- Afiş varken afişin dışındaki dokunuşlar oyuna geçer.

## Yaş ve içerik ayarları

| Oyun türü | Önerilen ayar |
|---|---|
| Çocuklara yönelik | `with_age_treatment(AgeTreatment::Child)` ve `with_max_ad_content_rating(ContentRating::General)` |
| Gençler dahil genel kitle | `with_age_treatment(AgeTreatment::Teen)` ve `ContentRating::ParentalGuidance` |
| Yetişkin | Yalnız içerik derecesi |

`with_age_treatment` verildiğinde eski etiketler (TFCD ve TFUA) reklam isteğine gönderilmez; izin yaşı altı bayrağı yine de izin formuna (UMP) gider. Google iki ayarın birlikte kullanımını belgelemediği için çakışma bu şekilde önlenir ve çekirdek bir uyarı yazar.

Bu ayarlar istemci tarafı sınırlardır. AdMob panelindeki uygulama düzeyi engelleme ve içerik ayarlarını da aynı düzeye getirin.

## Reklam sesi

```rust
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

fn ses_ayari_degisti(mut ads: AdsCtl) {
    ads.set_app_muted(true);  // oyunda ses kapalıysa reklam da sessiz
    ads.set_app_volume(0.5);  // 0.0 ..= 1.0, oyunun ses düzeyine göre
}
```

SDK başlamadan çağrılırsa değer saklanır ve SDK başlayınca uygulanır.

## Test modu ve test cihazları

- **Test modu** hata ayıklama derlemesinde varsayılan olarak açıktır: tanımladığınız birimler yerine Google'ın test birimleri kullanılır (`bevy_mobile_ads::test_units`). Yayın derlemesinde `.with_test_mode(false)` verin.
- **Gerçek birimleri** geliştirme sırasında denemek için telefonu test cihazı yapın: `.with_test_devices([...])` ya da AdMob panelinde **Ayarlar › Test cihazları**.
- Kendi gerçek reklamınıza tıklamak ya da onu tekrar tekrar görüntülemek geçersiz trafik sayılır ve AdMob hesabının kapatılmasına yol açabilir.

## Hata ayıklama araçları

| Çağrı | Etkisi |
|---|---|
| `open_ad_inspector()` | Google Ad Inspector'ı açar. Kapanınca `AdInspectorClosed` gelir. |
| `open_debug_menu(ad)` | Yuvanın birimi için Google'ın hata ayıklama menüsünü açar (test modunda test birimi). |
| `reset_consent()` | Kayıtlı izni siler; form sonraki açılışta yeniden sorulur. **Yalnız test için.** |

Bu çağrıları yayın derlemesinde oyuncuya açmayın.

## Motorsuz kullanım

Bevy kullanmayan bir oyun ya da kendi döngüsü olan bir motor için çekirdek doğrudan kullanılabilir:

```toml
[dependencies]
bevy_mobile_ads = { git = "https://github.com/veriset-dev/bevy-mobile-ads", default-features = false }
```

```rust
use bevy_mobile_ads::prelude::*;
use bevy_mobile_ads::test_units as tu;

let mut ads = AdsCore::new(AdsConfig::new([
    AdSlot::rewarded("odul", AdUnit::new(tu::ANDROID_REWARDED, tu::IOS_REWARDED)).preload(),
]));
ads.start(); // izin akışı + SDK

// Oyun döngüsünde her karede bir kez:
for olay in ads.update() {
    if let AdEvent::RewardEarned { reward, .. } = olay {
        // ödül ver
        let _ = reward;
    }
}
```

- Süreçte tek bir `AdsCore` olmalıdır; yenisi oluşturulursa eskisi olay almaz.
- Android'de `AdsCore::new`'den önce Activity verilmelidir: `bevy_mobile_ads::android::set_activity(app.vm_as_ptr(), app.activity_as_ptr())`. Bevy eklentisi bunu kendisi yapar. Ayrıntı: [Android kurulumu](kurulum-android.md#motorsuz-kullanımda-activity).
- Tam bir örnek: `sample/rust/src/lib.rs`.

## Birim testleri

Masaüstünde (Android ve iOS dışı hedeflerde) çekirdek sahte bir arka uçla çalışır ve her isteğe anında yanıt verir. Davranışı `mock()` ile ayarlayabilirsiniz:

```rust
use bevy_mobile_ads::prelude::*;

let mut ads = AdsCore::new(AdsConfig::new([
    AdSlot::rewarded("odul", AdUnit::new("a", "i")).preload(),
]));
let sahte = ads.mock().expect("masaüstünde sahte arka uç");
sahte.set_fill(true);                 // false: yüklemeler "dolum yok" ile başarısız olur
sahte.set_consent_granted(true);      // false: izin reddedilmiş gibi davranır
sahte.set_reward("coins", 10);        // ödüllü gösterimde gelecek ödül
ads.start();
```

`MockControl` ayrıca son verilen ses ayarlarını (`audio()`) ve SSV kimliğini (`ssv()`) okumanızı sağlar.
