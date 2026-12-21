# Android kurulumu

[English](../setup-android.md) · **Türkçe**

Android köprüsü, `android/` klasöründeki bir Gradle kütüphane modülüdür. Java ile yazılmıştır; oyun projesinde Kotlin eklentisi gerekmez. Rust tarafı köprüye JNI ile bağlanır.

## Gereksinimler

- Gradle ile paketlenen bir Android uygulaması (Bevy'nin `examples/mobile/android_example` düzeni gibi)
- `minSdk` 24 (Android 7.0) ya da üzeri, `compileSdk` 36
- JDK 17
- **GameActivity** (önerilir; aşağıya bakın)

## 1. Modülü Gradle'a ekleyin

`settings.gradle.kts`:

```kotlin
include(":bevy-mobile-ads")
project(":bevy-mobile-ads").projectDir = file("../bevy-mobile-ads/android") // bu deponun android/ klasörü
```

Uygulama modülünün `build.gradle.kts` dosyası:

```kotlin
dependencies {
    implementation(project(":bevy-mobile-ads"))
}
```

Modül, Google Mobile Ads (`play-services-ads`) ve UMP (`user-messaging-platform`) kütüphanelerini `api` bağımlılığı olarak getirir; ayrıca eklemeniz gerekmez.

## 2. AdMob uygulama kimliğini manifeste yazın

`AndroidManifest.xml`, `<application>` içine:

```xml
<meta-data
    android:name="com.google.android.gms.ads.APPLICATION_ID"
    android:value="ca-app-pub-XXXXXXXXXXXXXXXX~YYYYYYYYYY" />
```

Bu değer **uygulama** kimliğidir (içinde `~` bulunur), reklam birimi kimliği değildir. Eksikse uygulama açılışta çöker.

Geliştirme için Google'ın test uygulama kimliği: `ca-app-pub-3940256099942544~3347511713`.

Gerçek ve test kimliği arasında derlemeye göre geçmek için yer tutucu kullanabilirsiniz:

```kotlin
// app/build.gradle.kts, defaultConfig içinde
manifestPlaceholders["gadAppId"] = (project.findProperty("gadAppId") as String?) ?: "ca-app-pub-3940256099942544~3347511713"
```

```xml
<meta-data android:name="com.google.android.gms.ads.APPLICATION_ID" android:value="${gadAppId}" />
```

Derleme: `gradle -PgadAppId=ca-app-pub-…~… :app:assembleRelease`.

## 3. GameActivity kullanın

Bevy'nin varsayılanı olan GameActivity (`androidx.games:games-activity`) ile bütün biçimler çalışır. Rust tarafında Bevy'nin `android-game-activity` özelliğini açın.

NativeActivity'de tam ekran reklamlar çalışır ancak **afiş görünmez**, çünkü pencerenin tamamını yerel kod çizer ve görünüm (View) hiyerarşisi yoktur.

## 4. Yayın derlemesi (R8)

Modül kendi R8 kurallarını getirir (`android/consumer-rules.pro`). Bu kurallar:

- Rust'ın JNI ile çağırdığı köprü sınıfını ve yöntemlerini küçültmeden korur;
- Google SDK'sının getirdiği eski Room ve WorkManager sürümlerinin tam modda çökmesini önler.

Yayın derlemesinde Android'in optimize kural dosyasını da kullanın:

```kotlin
buildTypes {
    release {
        isMinifyEnabled = true
        proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
    }
}
```

## Bevy ile kullanım

`AdsPlugin`, Activity'yi Bevy'nin `ANDROID_APP` değerinden kendisi alır; başka bir adım gerekmez. Bevy'nin `android-game-activity` özelliğini açın ve giriş noktasını `#[bevy_main]` ile işaretleyin; tam örnek `sample/bevy/` klasöründedir (`BEVY=1 sample/android/build.sh`).

Tam ekran reklam öndeyken Android oyunun Activity'sini duraklatır ve Bevy güncellemeyi durdurur. O reklamın olayları (`Shown`, `RewardEarned`, …) oyun geri döndüğünde ilk karede, sırasıyla birlikte gelir.

## Motorsuz kullanımda Activity

Bevy eklentisi olmadan `AdsCore` kullanıyorsanız, `AdsCore::new` çağrısından **önce** Activity'yi verin:

```rust,ignore
// android-activity AndroidApp
bevy_mobile_ads::android::set_activity(app.vm_as_ptr(), app.activity_as_ptr());
```

Bu çağrı şarttır: android-activity 0.6, `ndk-context` içine Activity yerine Application koyar ve reklamlar bir Activity olmadan gösterilemez.

## Köprü nasıl çalışır

- Rust, `org.veriset.ads.VerisetAds` sınıfını Activity'nin sınıf yükleyicisiyle bulur. Yerel iş parçacıkları yalnız sistem sınıf yükleyicisini gördüğü için bu gereklidir.
- Geri çağrı yöntemi (`nativeOnEvent`) çalışma anında kaydedilir; bu sayede köprü GameActivity ve NativeActivity ile aynı şekilde çalışır.
- Bütün SDK çağrıları Java tarafında UI iş parçacığına aktarılır.
- Activity yeniden oluşturulursa reklamlar yeni Activity'ye bağlanır; Activity yok edildiğinde afişler serbest bırakılır.

Köprü sınıfı bulunamazsa (modül eklenmemişse) reklamlar kapalı kalır, her yükleme `FailedToLoad` ile döner ve hata logcat'e yazılır.

## Doğrulama

```sh
adb logcat -s Ads VerisetAds
```

İlk istekte Google SDK'sı, cihazın test cihazı olup olmadığını ve test cihazı kimliğini logcat'e yazar.
