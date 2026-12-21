# Mimari

[English](../architecture.md) · **Türkçe**

## Katmanlar

| Katman | Konum | Sorumluluk |
|---|---|---|
| Ayarlar ve tipler | `src/config.rs`, `src/event.rs` | `AdSlot`, `AdUnit`, `AdsConfig`, `AdEvent` ve durum tipleri |
| Çekirdek | `src/core.rs` | Yuva durum makinesi, izin kapısı, bekleyen istekler, yeniden yükleme ve geri çekilme, ses ayarlarının saklanması |
| Arka uç arayüzü | `src/backend/mod.rs` | `Backend` özelliği (trait), ham olay kanalı, olay kodları |
| Android arka ucu | `src/backend/android.rs` | JNI: `org.veriset.ads.VerisetAds` Java sınıfını çağırır |
| iOS arka ucu | `src/backend/ios.rs` | C ABI: `veriset_ads_ios_*` işlevlerini çağırır |
| Sahte arka uç | `src/backend/mock.rs` | Masaüstü ve testler: her isteğe anında yanıt |
| Bevy eklentisi | `src/plugin.rs` | `Ads` kaynağı, `AdsCtl`, `AdEvent` mesajları, `fullscreen_ad_showing` |
| SSV doğrulayıcı | `src/ssv.rs` | Sunucu tarafı ödül geri çağrısının imza doğrulaması (`ssv` özelliği) |
| Android köprüsü | `android/` | Java: Google Mobile Ads ve UMP çağrıları, afiş yerleşimi, yaşam döngüsü |
| iOS köprüsü | `ios/` | Objective-C: Google Mobile Ads ve UMP çağrıları, afiş yerleşimi, ATT |

## Veri akışı

```text
 oyun ──istek──► AdsCore ──Backend──► köprü (Java / Obj-C) ──► Google SDK
                    ▲                                              │
                    │                    SDK geri çağrısı           │
 oyun ◄─AdEvent── update() ◄── kanal ◄── emit(Raw) ◄───────────────┘
```

1. Oyun bir istek gönderir (`load`, `show`, …). Çekirdek yuvanın durumunu günceller ve arka uca iletir; SDK henüz başlamadıysa isteği bekletir.
2. Köprü isteği platformun ana iş parçacığına aktarır ve SDK'yı çağırır.
3. SDK geri çağrıları köprüde ham olaya (`Raw`) çevrilir ve süreç genelindeki tek kanala yazılır.
4. Oyun her karede `update()` çağırır (Bevy'de eklenti `First` takımında yapar). Çekirdek kanalı boşaltır, durumları günceller, zamanlayıcıları çalıştırır ve oyuna `AdEvent` listesi döndürür.

Bu düzenin sonuçları:

- Oyun kodu hiçbir zaman SDK geri çağrısının iş parçacığında çalışmaz.
- Olaylar oyunun kendi kare sırasıyla gelir; kilit ya da eşzamanlılık düşünmek gerekmez.
- Süreçte tek bir `AdsCore` olmalıdır: yeni çekirdek kanalı kendine alır, eskisi olay almaz.

## Yuva durumları

```text
 Empty ──load──► Loading ──Loaded──► Ready ──show──► Showing ──Dismissed──► Empty
                    │                                   │                     │
                    └─FailedToLoad─► Failed             └─FailedToShow─► Empty │
                                       │                                      │
                  auto_reload: 2…64 sn sonra yeniden ◄─────────── auto_reload ┘
```

Afişler `Showing` durumuna geçmez; görünürlükleri ayrı tutulur (`is_banner_visible`).

## İzin kapısı

`start()` köprünün `init` çağrısını yapar: UMP izin bilgisi güncellenir, gerekirse form gösterilir, iOS'ta isteğe bağlı ATT sorulur ve reklam istenebiliyorsa SDK başlatılır. `Initialized` olayı gelene kadar bütün yüklemeler bekletilir. İzin bilgisi alınamazsa (çevrimdışı ilk açılış) `init` artan aralıklarla yeniden çağrılır.

## Olay kodları

Rust, Java ve Objective-C aynı sayısal kodları kullanır. Bir kod eklenir ya da değiştirilirse üç taraf birlikte güncellenmelidir: `src/backend/mod.rs` (`kind`), `android/src/main/java/org/veriset/ads/VerisetAds.java`, `ios/Sources/VerisetAds/VerisetAds.m`.

| Kod | Olay |
|---|---|
| 0 | `CONSENT` |
| 1 | `INITIALIZED` |
| 2 | `LOADED` |
| 3 | `FAILED_LOAD` |
| 4 | `SHOWN` |
| 5 | `FAILED_SHOW` |
| 6 | `IMPRESSION` |
| 7 | `CLICKED` |
| 8 | `DISMISSED` |
| 9 | `REWARD` |
| 10 | `PAID` |
| 11 | `PRIVACY_CLOSED` |
| 12 | `INSPECTOR_CLOSED` |

Biçim (`AdFormat`), afiş konumu (`BannerPosition`), afiş boyutu (`BannerSize`), yaş işlemi (`AgeTreatment`) ve test bölgesi (`DebugGeography`) numaraları da köprülerle ortaktır; `src/config.rs` içindeki değerleri değiştirmeyin.

## Platform seçimi

| Hedef | Arka uç |
|---|---|
| `target_os = "android"` | Android (JNI). Java sınıfı bulunamazsa reklamlar kapalı kalır, yüklemeler hata döner. |
| `target_os = "ios"` | iOS (C ABI). Semboller uygulamanın son bağlamasında Swift paketinden gelir. |
| Diğerleri | Sahte arka uç |

## Özellikler (Cargo features)

| Özellik | Varsayılan | Açıklama |
|---|---|---|
| `bevy` | Açık | Bevy 0.20 eklentisi |
| `ssv` | Kapalı | Sunucu tarafı ödül doğrulayıcı (`p256`, `base64`, `serde_json` getirir) |

## SDK sürümlerini yükseltme

1. Android: `android/build.gradle.kts` içinde `play-services-ads` ve `user-messaging-platform` sürümlerini değiştirin.
2. iOS: `ios/Package.swift` içindeki paket sürümlerini değiştirin; `ios/Package.resolved` dosyasını Xcode ya da `swift package resolve` ile yenileyin.
3. Google'ın sürüm notlarında kaldırılan ya da adı değişen API'leri köprülerde düzeltin.
4. Örnek uygulamayı iki platformda çalıştırın ve [doğrulama tablosunu](dogrulama.md) güncelleyin.
5. README'deki [gereksinimler](../../README.tr.md#gereksinimler) tablosunu güncelleyin.
