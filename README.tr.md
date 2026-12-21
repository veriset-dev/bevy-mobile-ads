# Bevy Mobile Ads

[English](README.md) · **Türkçe**

[![crates.io](https://img.shields.io/crates/v/bevy_mobile_ads.svg)](https://crates.io/crates/bevy_mobile_ads) [![docs.rs](https://img.shields.io/docsrs/bevy_mobile_ads)](https://docs.rs/bevy_mobile_ads) [![Lisans](https://img.shields.io/crates/l/bevy_mobile_ads.svg)](#lisans)

**Rust ve Bevy oyunları için Google Mobile Ads (AdMob) ve User Messaging Platform köprüsü — Android ve iOS.**

Bevy Mobile Ads, Rust ile yazılmış bir oyunu Google'ın **resmi** reklam ve izin SDK'larına doğrudan bağlar. Arada üçüncü taraf bir reklam katmanı yoktur: Android'de Google'ın Java SDK'sı, iOS'ta Google'ın Swift paketi çalışır; Rust tarafı yalnız ince bir köprü ve oyun dostu bir durum makinesidir.

[Hızlı başlangıç](#hızlı-başlangıç) · [Belgeler](#belgeler) · [Örnek uygulama](docs/tr/ornek-uygulama.md) · [Doğrulama durumu](docs/tr/dogrulama.md) · [Lisans](#lisans)

> VERISET tarafından [veriset.org](https://veriset.org) altında geliştirilir. Google LLC ile bağlantılı değildir; Google, AdMob ve Google Mobile Ads, Google LLC'nin markalarıdır. Bevy projesinin resmi bir parçası değildir; Bevy topluluğu için geliştirilmiş bağımsız bir pakettir.

---

## Öne çıkanlar

- **Resmi SDK'lar, tek API.** Android ve iOS aynı Rust çağrılarıyla yönetilir; platform farkları köprülerin içinde kalır.
- **Önce izin.** UMP izin formu SDK'dan önce çalışır; izin yokken hiçbir reklam isteği gönderilmez. Çevrimdışı ilk açılışta izin kendiliğinden yeniden sorulur.
- **Yuva modeli.** Oyun reklamlara ad verir (`"odul"`, `"bolum_sonu"`); önceden yükleme, gösterim sonrası yeniden yükleme ve üstel geri çekilmeli yeniden deneme yuva ayarıdır.
- **Bevy 0.20 eklentisi.** `AdsPlugin`, `AdsCtl` sistem parametresi, `AdEvent` mesajları ve oyunu tam ekran reklam sırasında durduran `fullscreen_ad_showing` koşulu.
- **Motor bağımsız çekirdek.** `default-features = false` ile Bevy'siz kullanılabilen `AdsCore`.
- **Masaüstünde sahte arka uç.** Oyun telefonsuz çalışır; dolum, izin ve ödül birim testlerinde ayarlanabilir.
- **Güvenli varsayılanlar.** Hata ayıklama derlemesinde her yuva otomatik olarak Google'ın test birimini kullanır; geliştirici kendi gerçek reklamına yanlışlıkla tıklamaz.
- **Aile oyunlarına hazır.** Yaş işlemi (çocuk/genç), en yüksek içerik derecesi, COPPA ve TFUA etiketleri.
- **Sunucu taraflı ödül doğrulaması.** İstemci SSV kimliği verir; aynı paketin `ssv` özelliği Google'ın imzalı geri çağrısını sunucuda doğrular.

## Desteklenen reklam biçimleri

| Biçim | Yuva kurucusu | Notlar |
|---|---|---|
| Afiş | `AdSlot::banner` | Uyarlanabilir (varsayılan), 320×50, 300×250, 320×100; üstte ya da altta |
| Geçiş | `AdSlot::interstitial` | Tam ekran |
| Ödüllü | `AdSlot::rewarded` | `RewardEarned` olayı, SSV desteği |
| Ödüllü geçiş | `AdSlot::rewarded_interstitial` | Tam ekran, ödüllü |
| Uygulama açılış | `AdSlot::app_open` | Gösterimi oyun tetikler |

Ayrıca: UMP izin ve gizlilik seçenekleri formları, iOS uygulama takip izni (ATT), gösterim başı gelir (`Paid`), reklam sesi ve ses düzeyi, Ad Inspector ve hata ayıklama menüsü.

## Gereksinimler

| Bileşen | Sürüm |
|---|---|
| Rust | 2024 sürümü (edition); `bevy` özelliğiyle Rust 1.97.1+ (Bevy 0.20'nin alt sınırı) |
| Bevy | 0.20 (isteğe bağlı) |
| Android | API 24 (Android 7.0) ve üzeri, Gradle ile paketlenen uygulama, GameActivity önerilir |
| iOS | iOS 13 ve üzeri, Xcode, Swift Package Manager |
| Google Mobile Ads SDK | Android 25.6.0, iOS 13.13.0 |
| User Messaging Platform | Android 4.0.0, iOS 3.1.0 |

SDK sürümleri `android/build.gradle.kts` ve `ios/Package.swift` dosyalarında sabitlenmiştir. Yükseltme adımları: [docs/mimari.md](docs/tr/mimari.md#sdk-sürümlerini-yükseltme).

## Hızlı başlangıç

**1. Paketi [crates.io](https://crates.io/crates/bevy_mobile_ads)'dan ekleyin**

```sh
cargo add bevy_mobile_ads
```

ya da `Cargo.toml` içine:

```toml
[dependencies]
bevy_mobile_ads = "0.1"
```

**2. Yuvaları tanımlayın ve olayları dinleyin**

```rust,no_run
use bevy::prelude::*;
use bevy_mobile_ads::prelude::*;

const ODUL: &str = "odul";

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(
            AdsPlugin::new([
                AdSlot::rewarded(ODUL, AdUnit::new("ca-app-pub-XXXXXXXXXXXXXXXX/1111111111", "ca-app-pub-XXXXXXXXXXXXXXXX/2222222222"))
                    .preload()
                    .auto_reload(),
                AdSlot::interstitial("bolum_sonu", AdUnit::new("ca-app-pub-XXXXXXXXXXXXXXXX/3333333333", "ca-app-pub-XXXXXXXXXXXXXXXX/4444444444"))
                    .preload()
                    .auto_reload(),
                AdSlot::banner("menu", AdUnit::new("ca-app-pub-XXXXXXXXXXXXXXXX/5555555555", "ca-app-pub-XXXXXXXXXXXXXXXX/6666666666"), BannerPosition::Bottom),
            ])
            .with_max_ad_content_rating(ContentRating::ParentalGuidance),
        )
        .add_systems(Update, (odul_ver, oyun.run_if(not(fullscreen_ad_showing))))
        .run();
}

/// "Reklam izle" düğmesine bağlayın: düğmeyi yalnız `ads.is_ready(ODUL)` iken gösterin.
fn reklam_izle(mut ads: AdsCtl) {
    ads.show(ODUL);
}

fn odul_ver(mut olaylar: MessageReader<AdEvent>) {
    for olay in olaylar.read() {
        if let AdEvent::RewardEarned { slot, reward } = olay {
            if slot == ODUL {
                // Oyuncuya reward.amount kadar ödül verin (reward.kind: AdMob'da birime girilen ödül adı).
            }
        }
    }
}

fn oyun() {
    // Tam ekran reklam açıkken çalışmaz.
}
```

Hata ayıklama derlemesinde yukarıdaki kimlikler yerine Google'ın test birimleri kullanılır. Yayın derlemesinde `.with_test_mode(false)` verin.

**3. Platform kurulumunu yapın**

- Android: Gradle modülünü ekleyin, manifeste AdMob uygulama kimliğini yazın → [docs/kurulum-android.md](docs/tr/kurulum-android.md)
- iOS: Swift paketini ekleyin, `-ObjC` bağlayıcı bayrağını ve `Info.plist` anahtarlarını girin → [docs/kurulum-ios.md](docs/tr/kurulum-ios.md)

## Belgeler

| Belge | İçerik |
|---|---|
| [Kullanım kılavuzu](docs/tr/kullanim.md) | Yuvalar, istekler, durum, olaylar, izin, afiş yerleşimi, yaş ve içerik ayarları, ses, hata ayıklama araçları, motorsuz kullanım, testler |
| [Android kurulumu](docs/tr/kurulum-android.md) | Gradle modülü, manifest, GameActivity, R8 |
| [iOS kurulumu](docs/tr/kurulum-ios.md) | Swift paketi, staticlib bağlama, `Info.plist`, ATT, Xcode projesi |
| [Ödül doğrulama (SSV)](docs/tr/odul-dogrulama.md) | İstemci kimliği, sunucuda imza doğrulama, tekrar koruması |
| [Mimari](docs/tr/mimari.md) | Çekirdek, arka uçlar, iş parçacıkları, olay kodları, SDK yükseltme |
| [Örnek uygulama](docs/tr/ornek-uygulama.md) | Android, iOS simülatörü ve gerçek cihazda örneği derleme ve çalıştırma |
| [Sorun giderme](docs/tr/sorun-giderme.md) | Açılışta çökme, boş reklam, görünmeyen afiş, izin formu hataları |
| [Yayın öncesi kontrol listesi](docs/tr/yayin-oncesi.md) | Mağazaya çıkmadan önce yapılacaklar |
| [Doğrulama durumu](docs/tr/dogrulama.md) | Hangi özelliğin hangi platformda nasıl denendiği |

## Nasıl çalışır

```text
 Oyun (Bevy sistemleri ya da kendi döngünüz)
   │  AdsCtl / AdsCore: load · show · hide · …          ▲ AdEvent
   ▼                                                    │
 AdsCore ── yuva durumları · izin kapısı · yeniden yükleme · olay kuyruğu
   │
   ├── Android ── JNI ──────► org.veriset.ads.VerisetAds (Java)   ─► Google Mobile Ads + UMP
   ├── iOS ────── C ABI ────► VerisetAds Swift paketi (Obj-C)     ─► Google Mobile Ads + UMP
   └── Masaüstü ─────────────► sahte arka uç (anında yanıt, testler için)
```

Bütün SDK çağrıları platformun ana iş parçacığında yapılır; SDK geri çağrıları tek bir kanala yazılır ve oyun bunları her karede `update()` ile kendi iş parçacığında okur. Ayrıntılar: [docs/mimari.md](docs/tr/mimari.md).

## Depo yapısı

```text
├── src/                 Rust paketi: çekirdek, ayarlar, olaylar, Bevy eklentisi, SSV doğrulayıcı
│   └── backend/         Android (JNI), iOS (C ABI) ve masaüstü sahte arka uçları
├── android/             Android köprüsü: Gradle kütüphane modülü (Java) ve R8 kuralları
├── ios/                 iOS köprüsü: Swift paketi (Objective-C)
├── sample/              Örnekler: Rust akışı, Bevy uygulaması, Android, iOS ve Xcode kabukları, iOS UI testi
└── docs/                Belgeler ve ekran görüntüleri
```

## Testler

```sh
cargo test --features ssv                     # masaüstü: çekirdek, sahte arka uç, SSV, README örnekleri
cargo check --target aarch64-apple-ios        # iOS derleme denetimi
. sample/ndk-env.sh && cargo check --target aarch64-linux-android --features bevy/android-game-activity
```

Cihaz üzerindeki doğrulamanın tam listesi ve denenmemiş alanlar: [docs/dogrulama.md](docs/tr/dogrulama.md).

## Kapsam dışı

Bu sürümde yok: yerel (native) reklamlar, aracılık (mediation) bağdaştırıcıları, Ad Manager biçimleri, uygulama öne gelince otomatik açılış reklamı, web ve masaüstü reklamları.

## Katkı

Hata bildirimleri ve değişiklik önerileri depo üzerinden kabul edilir. Bir değişiklik göndermeden önce:

1. `cargo test --features ssv` ve iki platform için `cargo check` hatasız geçmeli.
2. Köprülere dokunan değişiklikler örnek uygulamayla en az bir cihazda denenmeli; [docs/dogrulama.md](docs/tr/dogrulama.md) güncellenmeli.
3. Olay ya da biçim numaraları değişiyorsa Rust, Java ve Objective-C tarafı birlikte değişmeli ([docs/mimari.md](docs/tr/mimari.md#olay-kodları)).

Katkılar, aşağıdaki çift lisans altında sunulmuş kabul edilir.

## Lisans

İsteğinize göre şu iki lisanstan biriyle kullanılabilir:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT lisansı ([LICENSE-MIT](LICENSE-MIT))

Google Mobile Ads ve User Messaging Platform SDK'ları bu depoya dahil değildir; Google'ın kendi koşullarıyla derleme sırasında indirilir.

---

Telif hakkı © 2026 VERISET A.Ş.
