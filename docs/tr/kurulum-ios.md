# iOS kurulumu

[English](../setup-ios.md) · **Türkçe**

iOS köprüsü, `ios/` klasöründeki bir Swift paketidir (kaynak Objective-C). Google Mobile Ads ve UMP paketlerini Swift Package Manager ile getirir. Rust tarafı köprünün C işlevlerini C ABI ile çağırır.

## Gereksinimler

- Xcode ve iOS 13 ya da üzeri dağıtım hedefi
- Rust hedefleri: `aarch64-apple-ios` (cihaz), `aarch64-apple-ios-sim` (Apple Silicon simülatörü)
- Rust oyunu **`staticlib`** olarak derlenmeli

## 1. Swift paketini ekleyin

Xcode'da **File › Add Package Dependencies… › Add Local…** ile bu deponun `ios/` klasörünü seçin ve uygulama hedefine **`VerisetAds`** ürününü ekleyin. Xcode, Google Mobile Ads ve User Messaging Platform paketlerini kendisi indirir.

Paket `AppTrackingTransparency` çerçevesini kendisi bağlar.

## 2. Bağlayıcı ayarları

- Hedefin **Other Linker Flags** ayarına `-ObjC` ekleyin. Google SDK'sının Objective-C kategorileri bu bayrak olmadan yüklenmez.
- Rust kütüphanesini **yalnız `staticlib`** olarak bağlayın. `cdylib` iOS için bağlanamaz, çünkü köprünün sembolleri (`veriset_ads_ios_*`) uygulamanın son bağlamasında Swift paketinden gelir.

```toml
# Oyunun Cargo.toml dosyası
[lib]
crate-type = ["staticlib"]
```

Rust kütüphanesini bir **Run Script** ön derleme adımıyla derleyip `LIBRARY_SEARCH_PATHS` içindeki bir klasöre koyun ve `OTHER_LDFLAGS` ayarına `-l<kütüphane_adı>` ekleyin. Hazır bir örnek: `sample/xcode/build-rust.sh` ve `sample/xcode/project.yml`.

Xcode'un ortamından gelen `SDKROOT` ve `LIBRARY_PATH` değişkenleri Rust'ın derleme betiklerini (build script) yanlış SDK'ya yönlendirebilir. Örnek betik cargo'yu bunlar olmadan çalıştırır:

```sh
env -u SDKROOT -u LIBRARY_PATH cargo rustc --release --lib --crate-type staticlib --target aarch64-apple-ios
```

## 3. Info.plist

| Anahtar | Gerekli | Açıklama |
|---|---|---|
| `GADApplicationIdentifier` | Evet | AdMob **uygulama** kimliği (`ca-app-pub-…~…`). Eksikse SDK açılışta `GADInvalidInitializationException` ile çöker. Test: `ca-app-pub-3940256099942544~1458002511` |
| `SKAdNetworkItems` | Evet (yayında) | Google'ın tam SKAdNetwork listesi: [Google Mobile Ads iOS hızlı başlangıç](https://developers.google.com/admob/ios/quick-start). Eksik öğeleri SDK konsola yazar. |
| `NSUserTrackingUsageDescription` | İsteğe bağlı | Varsa izin formundan sonra uygulama takip izni (ATT) bir kez sorulur; yoksa sorulmaz. |
| `UIApplicationSceneManifest` | Evet (iOS 27) | iOS 27, sahne yaşam döngüsü bildirmeyen uygulamayı açılışta kapatır. Bevy için [Bevy ile kullanım](#bevy-ile-kullanım) bölümüne bakın. |

Derleme ayarıyla gerçek ve test kimliği arasında geçmek için `Info.plist` içinde bir değişken kullanabilirsiniz:

```xml
<key>GADApplicationIdentifier</key><string>$(GAD_APPLICATION_ID)</string>
```

```sh
xcodebuild … GAD_APPLICATION_ID="ca-app-pub-…~…" build
```

## Bevy ile kullanım

`AdsPlugin` köprüyü doğrudan kullanır; oyunun, her Bevy iOS uygulamasının ihtiyaç duyduğu üç şeyi sağlaması gerekir. Çalışan tam örnek `sample/bevy/` ve `sample/xcode/bevy-main.m` dosyalarındadır (Xcode şeması `VerisetBevyXcode`).

1. **Giriş noktası.** `#[bevy_main]` yalnız Android giriş noktasını üretir. iOS için bir tane dışa açın ve Objective-C'deki küçük bir `main` içinden çağırın:

   ```rust,ignore
   #[cfg(target_os = "ios")]
   #[unsafe(no_mangle)]
   pub extern "C" fn main_rs() {
       main();
   }
   ```

2. **Tam ekran pencere.** Bevy'nin varsayılan penceresi 1280×720'dir; iOS'ta winit bu durumda oyun görünümünü ekrandan büyük açar ve uyarlanabilir afiş "Ad size will not fit on screen" hatası verir. Tam ekran pencere kipi kullanın:

   ```rust,ignore
   DefaultPlugins.set(WindowPlugin {
       primary_window: Some(Window { mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary), ..default() }),
       ..default()
   })
   ```

3. **Sahne yaşam döngüsü (iOS 27).** Bevy 0.20'nin kullandığı winit 0.30 `UIScene` kullanmaz ve iOS 27 böyle bir uygulamayı açmaz. `sample/xcode/bevy-main.m` bir sahne temsilcisi (`BevyScene`) tanımlar ve winit'in penceresini görünür olurken o sahneye taşır (yaklaşık 35 satır). Dosyayı oyununuzun Xcode projesine kopyalayın ve `Info.plist` içindeki `UIApplicationSceneManifest` altında `UISceneDelegateClassName` değerini `BevyScene` yapın.

## Köprü nasıl çalışır

- Rust, `include/VerisetAds.h` içindeki `veriset_ads_ios_*` işlevlerini çağırır; köprü her olayda Rust'taki `veriset_ads_on_event` işlevine döner.
- Bütün SDK çağrıları ana kuyruğa (`dispatch_get_main_queue`) aktarılır.
- Afişler uygulamanın ana penceresinin kök görünüm denetleyicisine eklenir ve güvenli alana yerleştirilir.

## XcodeGen ile proje

`sample/xcode/` klasörü, Xcode projesini XcodeGen ile üretir; gerçek bir oyunun izleyeceği yolun aynısıdır (Xcode projesi + yerel Swift paketi + Rust staticlib):

```sh
brew install xcodegen
cd sample/xcode
./gen-plist.sh            # ../ios/Info.plist dosyasından derleme değişkenli Info.plist üretir
xcodegen generate
```

XcodeGen'in `info:` bölümünü kullanmayın: `Info.plist` dosyasını yeniden yazar ve `GADApplicationIdentifier` silinir. Örnek, plist dosyasını bu yüzden ayrı bir betikle üretir.

## İmzalama

Xcode'un yönettiği geliştirme profili elle imzalamada kabul edilmez. Komut satırından derlerken otomatik imzalamayı kullanın:

```sh
xcodebuild … CODE_SIGN_STYLE=Automatic DEVELOPMENT_TEAM=<TAKIM_KIMLIGI> build
```

## Doğrulama

Hata ayıklama derlemesinde (`DEBUG=1`) köprü, SDK'ya giden yaş ve içerik ayarlarını konsola yazar:

```text
VerisetAds istek ayarı: yaş=2 derece=G tfcd=(null) tfua=(null)
```

Cihazda konsolu görmek için:

```sh
xcrun devicectl device process launch --console --device <UDID> <bundle-kimliği>
```
