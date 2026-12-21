# Sorun giderme

[English](../troubleshooting.md) · **Türkçe**

## Uygulama açılışta çöküyor

| Platform | Belirti | Neden ve çözüm |
|---|---|---|
| Android | `IllegalStateException`: "The Google Mobile Ads SDK was initialized incorrectly" | Manifestte `com.google.android.gms.ads.APPLICATION_ID` yok. [Android kurulumu, adım 2](kurulum-android.md#2-admob-uygulama-kimliğini-manifeste-yazın). |
| Android (yayın) | `Failed to create an instance of androidx.work.impl.WorkDatabase` | R8 tam modu Room veritabanı sınıfını silmiş. Modülün `consumer-rules.pro` dosyası bunu önler; modülün projeye `implementation(project(...))` ile eklendiğini kontrol edin. |
| iOS | `GADInvalidInitializationException` | `Info.plist` içinde `GADApplicationIdentifier` yok ya da boş. XcodeGen kullanıyorsanız `info:` bölümü plist'i yeniden yazmış olabilir. [iOS kurulumu](kurulum-ios.md#xcodegen-ile-proje). |
| iOS 27 | Uygulama hemen kapanıyor | `UIApplicationSceneManifest` eksik. [iOS kurulumu, Info.plist](kurulum-ios.md#3-infoplist). |
| iOS 27, Bevy | Sahne bildirimi olduğu hâlde uygulama hemen kapanıyor; konsolda "UIScene lifecycle" yazıyor | winit 0.30 `UIScene` kullanmaz. [iOS kurulumu, Bevy ile kullanım](kurulum-ios.md#bevy-ile-kullanım), adım 3. |

## iOS'ta bağlama hatası: `veriset_ads_ios_*` bulunamadı

- Swift paketi uygulama hedefine eklenmemiş (`VerisetAds` ürünü).
- Rust kütüphanesi `cdylib` olarak derlenmiş. iOS için yalnız `staticlib` desteklenir.
- `-ObjC` bağlayıcı bayrağı eksik.

## Cihaza kurulumda "Not a valid bundle"

`Info.plist` içindeki `CFBundleExecutable` değeri, Xcode'un ürettiği çalıştırılabilir dosyanın adıyla uyuşmuyor. Sabit ad yerine `$(EXECUTABLE_NAME)` ve `$(PRODUCT_BUNDLE_IDENTIFIER)` kullanın.

## Reklam gelmiyor: `No ad to show` / `No fill`

Yeni oluşturulan reklam birimlerinde bu hata olağandır.

1. **Test modunda deneyin.** Hata ayıklama derlemesinde test birimleri her zaman dolar. Test birimleri çalışıyorsa köprü ve kurulum doğrudur.
2. **Cihazı test cihazı yapın.** Gerçek birimleri geliştirme sırasında denemek için `.with_test_devices([...])` kullanın ya da cihazı AdMob panelinde **Ayarlar › Test cihazları** listesine ekleyin. iOS'ta panel cihazın reklam kimliğini (IDFA) ister; bunun için uygulamanın ATT izni alması gerekir ve SDK kimliği konsola her zaman yazmaz.
3. **Bekleyin.** Yeni uygulama ve birimlerin reklam sunmaya başlaması saatler sürebilir.
4. **Uygulama durumu.** Mağazada yayımlanmamış ve AdMob'da mağaza kaydına bağlanmamış uygulamalar "Sınırlı reklam sunumu" durumunda olabilir.

`.auto_reload()` verilmiş yuvalar başarısız yüklemeyi 2–64 saniye aralıklarla kendisi yeniden dener.

## Afiş görünmüyor

- **Android, NativeActivity:** afiş için GameActivity gerekir. [Android kurulumu, adım 3](kurulum-android.md#3-gameactivity-kullanın).
- `show("menu")` çağrılmamış ya da `hide` ile gizlenmiş: `is_banner_visible` ile kontrol edin.
- Afiş yerel bir görünüm olarak oyunun üstünde çizilir, oyun arayüzünün arkasında kalmaz. Afiş oyunun düğmelerini örtüyorsa oyun arayüzünü `banner_height` kadar yukarı alın.
- **iOS, Bevy, "Ad size will not fit on screen" ile `FailedToLoad`:** oyun penceresi tam ekran değil. [iOS kurulumu, Bevy ile kullanım](kurulum-ios.md#bevy-ile-kullanım), adım 2.

## İzin formu hata 3 ya da 4 dönüyor

AdMob panelinde uygulama için yayımlanmış bir GDPR mesajı yoksa UMP "form yapılandırılmamış" hatası döner (Android'de kod 3, iOS'ta kod 4). Bu durumda `ConsentInfo.can_request_ads` yine doğru olur ve reklamlar çalışır; ancak AB ve Birleşik Krallık'ta yayın öncesi **Gizlilik ve mesajlaşma** bölümünde bir GDPR mesajı oluşturulmalıdır.

İzin formunu AB dışında denemek için:

```rust
use bevy_mobile_ads::prelude::*;
use bevy_mobile_ads::DebugGeography;

let eklenti = AdsPlugin::new([/* yuvalar */])
    .with_debug_geography(DebugGeography::Eea)
    .with_test_devices(["<cihaz kimliği>"]);
```

## Ad Inspector açılmıyor

Ad Inspector yalnız test cihazında açılır; açılamazsa `AdInspectorClosed` olayı hata ile gelir. SDK başlamadan (`Initialized` öncesi) çağrılırsa da açılmaz.

> Not: iOS'ta Ad Inspector, hesapta kayıtlı test cihazı yokken de açılabilir. Ad Inspector'ın açılması cihazın test cihazı olduğunu kanıtlamaz.

## Ödüllü reklam düğmesine basınca kısa bir gecikme var

Reklam önceden yüklenmişse (`is_ready` doğru) kalan yaklaşık bir saniyelik gecikme Google SDK'sının kendi açılış süresidir: Android reklam için ayrı bir ekran (Activity) açar, ardından video ya da web görünümünü başlatır. Hata ayıklama derlemelerinde, ilk gösterimde ve düşük donanımlı cihazlarda daha uzun sürebilir.

## Olay gelmiyor

- `update()` her karede çağrılıyor mu? (Bevy eklentisi bunu kendisi yapar.)
- Süreçte ikinci bir `AdsCore` oluşturulmuş olabilir: yalnız en son oluşturulan olay alır.
- Android'de köprü sınıfı bulunamamış olabilir; logcat'te `bevy_mobile_ads` ile başlayan hata satırlarına bakın.

## Log satırları

| Kaynak | Android (logcat etiketi) | iOS (konsol) |
|---|---|---|
| Rust çekirdeği | `log` paketi üzerinden (Bevy `LogPlugin` ile), `bevy_mobile_ads:` önekiyle | Aynı |
| Köprü | `VerisetAds` | `VerisetAds …` |
| Google SDK | `Ads` | `<Google>` (cihazda `OS_ACTIVITY_DT_MODE=YES` ile) |
