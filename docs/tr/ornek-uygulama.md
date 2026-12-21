# Örnek uygulama

[English](../sample-app.md) · **Türkçe**

`sample/` klasörü, köprüleri uçtan uca deneyen küçük bir uygulamadır. Reklam akışı Rust'ta yazılmıştır (`sample/rust/src/lib.rs`) ve motorsuz `AdsCore` kullanır; platform kabukları yalnız pencereyi açar ve akışı her karede ilerletir.

| Klasör | İçerik |
|---|---|
| `sample/rust/` | Ortak reklam akışı (Rust) |
| `sample/bevy/` | Aynı akış bir Bevy uygulamasında: `DefaultPlugins` + `AdsPlugin` |
| `sample/android/` | GameActivity kabuğu, Gradle projesi |
| `sample/ios/` | Objective-C kabuğu ve Xcode projesi gerektirmeyen derleme betiği |
| `sample/xcode/` | Xcode projesi (XcodeGen), gerçek oyunların izleyeceği yol: örnek (`VerisetSampleXcode`), Bevy örneği (`VerisetBevyXcode`) ve UI testi |
| `sample/ndk-env.sh` | cargo-ndk olmadan NDK derleyicisini ve JDK 17'yi ayarlar |

## Akış

Uygulama açıldığında sırasıyla:

1. İzin akışı ve SDK başlatma
2. Alt afiş
3. Birkaç saniye sonra geçiş reklamı
4. Geçiş kapanınca ödüllü reklam (`RewardEarned` olayı)
5. Ad Inspector
6. İzni sıfırlama ve hata ayıklama menüsü

Akışta yaş işlemi (genç), içerik derecesi (G), reklam sesi ayarları ve SSV kimliği de açıktır. Her olay `VerisetSample` etiketiyle loglanır.

`VERISET_SAMPLE_EXTRA=1` ile uygulama ikinci akışı çalıştırır: AB izin formu (hata ayıklama bölgesi), ardından ödüllü geçiş reklamı, uygulama açılış reklamı ve gizlilik seçenekleri formu; sonunda izni sıfırlar, böylece bir sonraki açılışta izin formu yeniden gelir.

Bevy örneği (`sample/bevy/`) Bevy sistemlerinden afiş, geçiş ve ardından ödüllü reklam gösterir; her olay `BEVY_ORNEK` önekiyle loglanır.

## Android

Cihaz bağlıyken:

```sh
sample/android/build.sh
adb install -r sample/android/app/build/outputs/apk/debug/app-debug.apk
adb logcat -s VerisetSample VerisetAds
```

Betik hata ayıklama ve küçültülmüş (R8) yayın APK'larını birlikte üretir. `BEVY=1 sample/android/build.sh` aynı kabuğa Bevy örneğini paketler. Varsayılan olarak Google'ın test uygulama kimliğiyle derler; kendi kimliğiniz için:

```sh
ANDROID_GAD_APP_ID="ca-app-pub-…~…" sample/android/build.sh
```

## iOS simülatörü

Xcode projesi gerekmez:

```sh
rustup target add aarch64-apple-ios-sim
sample/ios/build.sh
xcrun simctl install booted sample/ios/build/VerisetSample.app
xcrun simctl launch --console-pty booted org.veriset.ads.sample
```

Simülatörde dokunma aracı olmadığı için akışı ortam değişkenleriyle yönetebilirsiniz:

| Değişken | Etkisi |
|---|---|
| `SIMCTL_CHILD_VERISET_SAMPLE_FIRST=odul` | İlk tam ekran reklam olarak ödüllüyü göster |
| `SIMCTL_CHILD_VERISET_SAMPLE_DELAY=12` | İlk tam ekran reklamdan önceki bekleme (saniye) |
| `SIMCTL_CHILD_VERISET_SAMPLE_AUTOCLOSE=32` | Açılan ekranın kendi kapatma düğmesine N saniye sonra kodla bas (yalnız deneme için) |

## iOS UI testi

Dokunma gerektiren akışlar (izin formu, ATT, ödüllü geçiş, uygulama açılış reklamı, gizlilik seçenekleri formu, afiş görünürken oyuna dokunma) XCUITest olarak çalışır:

```sh
cd sample/xcode && ./gen-plist.sh && xcodegen generate
xcodebuild test -project VerisetSampleXcode.xcodeproj -scheme VerisetSampleXcode \
  -destination 'platform=iOS Simulator,name=iPhone 17'
```

Test uygulamayı İngilizce çalıştırır ve ilerleyişi uygulamanın kendi logundan okur. ATT penceresinin yeniden gelmesi için önce `xcrun simctl privacy booted reset all org.veriset.ads.sample` çalıştırın.

## iOS'ta Bevy örneği

```sh
xcodebuild -project VerisetSampleXcode.xcodeproj -scheme VerisetBevyXcode \
  -destination 'platform=iOS Simulator,name=iPhone 17' -derivedDataPath build/dd build
xcrun simctl install booted build/dd/Build/Products/Debug-iphonesimulator/VerisetBevyXcode.app
SIMCTL_CHILD_VERISET_SAMPLE_AUTOCLOSE=12 xcrun simctl launch --console-pty booted org.veriset.ads.sample
```

## iOS gerçek cihaz

**Derleme betiğiyle:**

```sh
rustup target add aarch64-apple-ios
IOS_SIGN_ID="Apple Development: …" \
IOS_PROFILE="$HOME/Library/Developer/Xcode/UserData/Provisioning Profiles/<profil>.mobileprovision" \
  sample/ios/build.sh device
xcrun devicectl device install app --device <UDID> sample/ios/build/VerisetSample.app
xcrun devicectl device process launch --console --device <UDID> org.veriset.ads.sample
```

Profil cihazı içermeli ve `org.veriset.ads.sample` kimliğini kapsamalıdır (takımın joker geliştirme profili yeterlidir). Kendi uygulama kimliğiniz için `IOS_GAD_APP_ID="ca-app-pub-…~…"` verin.

**Xcode projesiyle:**

```sh
brew install xcodegen
cd sample/xcode
./gen-plist.sh && xcodegen generate
xcodebuild -project VerisetSampleXcode.xcodeproj -scheme VerisetSampleXcode \
  -destination 'generic/platform=iOS' -derivedDataPath build/dd \
  CODE_SIGN_STYLE=Automatic DEVELOPMENT_TEAM=<TAKIM_KIMLIGI> build
xcrun devicectl device install app --device <UDID> build/dd/Build/Products/Debug-iphoneos/VerisetSampleXcode.app
```

Kendi uygulama kimliğiniz için `GAD_APPLICATION_ID="ca-app-pub-…~…"` derleme ayarını ekleyin.

Telefon kilitliyken `devicectl` uygulamayı başlatamaz ("Locked"); kilidi açıp yeniden deneyin. `"OS_ACTIVITY_DT_MODE":"YES"` ortam değişkeni Google SDK'sının konsol satırlarını da görünür yapar.

## Gerçek reklam birimleriyle deneme

| Değişken | Etkisi |
|---|---|
| `VERISET_SAMPLE_UNITS="afiş,geçiş,ödüllü"` | Bu platformun gerçek birim kimlikleri. Verilirse test modu kapanır. |
| `VERISET_SAMPLE_TEST_DEVICES="id1,id2"` | Test cihazı kimlikleri |
| `VERISET_SAMPLE_PROBE=1` | Reklam göstermez; yalnız yükler ve Ad Inspector'ı açar |

> **Uyarı:** Telefon test cihazı değilse gerçek reklam gelir. Kendi reklamınıza tıklamayın; geçersiz trafik AdMob hesabının kapatılmasına yol açabilir.

Android'de uygulamaya ortam değişkeni verilemez. Hata ayıklama derlemesinde aynı anahtarlar uygulamanın kendi dosyasından okunur:

```sh
adb shell "run-as org.veriset.ads.sample sh -c 'mkdir -p files; echo VERISET_SAMPLE_UNITS=a,b,c > files/sample.env'"
adb shell "run-as org.veriset.ads.sample rm files/sample.env"   # silmek için
```
