# Doğrulama durumu

[English](../verification.md) · **Türkçe**

Bu sayfa her özelliğin hangi ortamda, nasıl denendiğini gösterir. Son güncelleme: 2026-12-21, sürüm 0.1.

**İşaretler:** ✅ çalıştırılarak doğrulandı · — platformda karşılığı yok

## Ortamlar

| Platform | Ortam |
|---|---|
| Android | API 34, GameActivity; hata ayıklama ve R8 ile küçültülmüş yayın derlemesi |
| iOS simülatörü | iPhone 17 ve iPhone 17e, iOS 27 |
| iOS cihaz | iPhone 11, iOS 26; derleme betiği ve Xcode projesi + yerel Swift paketi yolları |

Reklamlar, aksi belirtilmedikçe Google'ın herkese açık test birimlerinden geldi. iOS'ta dokunma gerektiren akışlar XCUITest olarak çalışır ([Örnek uygulama](ornek-uygulama.md#ios-ui-testi)).

## Sonuçlar

| Özellik | Android | iOS |
|---|---|---|
| İzin (UMP) → SDK başlatma | ✅ | ✅ simülatör ve cihaz |
| AB izin formu gösterildi ve yanıtlandı | ✅ | ✅ simülatör |
| Afiş (alt, uyarlanabilir, güvenli alanın üstünde) | ✅ | ✅ simülatör ve cihaz |
| Afiş yüksekliği oyuna geliyor | ✅ 128 dp | ✅ 122–126 pt (simülatör), 129 pt (cihaz) |
| Afiş varken dokunma oyuna geçiyor | ✅ | ✅ simülatör |
| Geçiş reklamı, kapanış ve `Dismissed` | ✅ | ✅ simülatör ve cihaz |
| Ödüllü reklam, `RewardEarned` ve kapanış | ✅ | ✅ simülatör ve cihaz |
| Ödüllü geçiş, `RewardEarned` ve kapanış | ✅ | ✅ simülatör |
| Uygulama açılış reklamı, kapanış ve `Dismissed` | ✅ | ✅ simülatör |
| Gizlilik seçenekleri formu, `PrivacyOptionsClosed` | ✅ | ✅ simülatör |
| Uygulama takip izni (ATT) | — | ✅ simülatör: izin formundan sonra soruldu; "İzin Ver" `att=3` olarak geri okundu |
| Yaş işlemi ve içerik derecesi SDK'ya ulaşıyor | ✅ geri okundu: `yaş=TEEN derece=G` | ✅ cihazda geri okundu: `yaş=2 derece=G` |
| Eski TFCD/TFUA etiketleri yaş işlemiyle birlikte gönderilmiyor | ✅ `tfcd=-1 tfua=-1` | ✅ `tfcd=(null) tfua=(null)` |
| Reklam sesi ve ses düzeyi | ✅ | ✅ |
| Ad Inspector açılıp kapanıyor, olay geliyor | ✅ | ✅ simülatör ve cihaz |
| Hata ayıklama menüsü | ✅ | ✅ simülatör ve cihaz |
| İzni sıfırlama: sonraki açılışta izin formu yeniden geliyor | ✅ | ✅ simülatör |
| SSV kimliği ödüllü reklama veriliyor | ✅ | ✅ |
| SSV sunucu doğrulaması (`ssv`) | ✅ birim testleri: Google biçiminde imzalı geri çağrı, değiştirilmiş geri çağrının reddi, Google'ın gerçek anahtar dosyası | ✅ aynı |
| Afiş arka planda ve tam ekran reklam altında duraklıyor | ✅ | — SDK'da API yok |
| Aynı süreçte Activity yeniden oluşturulması | ✅ reklamlar yeni Activity'de | — |
| R8 ile küçültülmüş yayın derlemesi | ✅ modülün kurallarıyla | — |
| Gerçek AdMob uygulama ve birimleri | ✅ istekler test cihazından olarak işaretlendi; reklamlar "Test Ad" etiketiyle geldi, birimdeki ödül ayarı olayda göründü, tam akış geçti | ✅ simülatör: reklamlar "Test mode" etiketiyle geldi, birimdeki ödül ayarı olayda göründü, tam akış geçti |
| Bevy `AdsPlugin` (`sample/bevy`): afiş, geçiş, ödüllü reklam, `RewardEarned` | ✅ | ✅ simülatör (iOS 27) |

`yaş`/`derece` değerleri köprülerin Türkçe log çıktısıdır: yaş işlemi ve en yüksek içerik derecesi.

## Ekran görüntüleri

| | Android | iOS |
|---|---|---|
| Afiş | [android_afis.jpg](../screenshots/android_afis.jpg) | [ios_afis.jpg](../screenshots/ios_afis.jpg) |
| Geçiş | [android_gecis.jpg](../screenshots/android_gecis.jpg) | [ios_gecis.jpg](../screenshots/ios_gecis.jpg) |
| Ödüllü | [android_odullu.jpg](../screenshots/android_odullu.jpg) | [ios_odullu.jpg](../screenshots/ios_odullu.jpg) |
| Ödüllü geçiş | [android_odullu_gecis.jpg](../screenshots/android_odullu_gecis.jpg) | [ios_odullu_gecis.jpg](../screenshots/ios_odullu_gecis.jpg) |
| Uygulama açılış | [android_acilis.jpg](../screenshots/android_acilis.jpg) | [ios_acilis.jpg](../screenshots/ios_acilis.jpg) |
| Gizlilik seçenekleri formu | [android_gizlilik_secenekleri.jpg](../screenshots/android_gizlilik_secenekleri.jpg) | [ios_gizlilik_secenekleri.jpg](../screenshots/ios_gizlilik_secenekleri.jpg) |
| ATT | — | [ios_takip_izni.jpg](../screenshots/ios_takip_izni.jpg) |
| Ad Inspector | [android_ad_inspector.jpg](../screenshots/android_ad_inspector.jpg) | [ios_ad_inspector.jpg](../screenshots/ios_ad_inspector.jpg) |
| Hata ayıklama menüsü | [android_hata_ayiklama_menusu.jpg](../screenshots/android_hata_ayiklama_menusu.jpg) | [ios_hata_ayiklama_menusu.jpg](../screenshots/ios_hata_ayiklama_menusu.jpg) |
| Bevy örneği | [android_bevy_gecis.jpg](../screenshots/android_bevy_gecis.jpg) | [ios_bevy_odullu.jpg](../screenshots/ios_bevy_odullu.jpg) |
| R8 derlemesi, Activity yeniden açılışı | [android_r8_yeniden_acilis_afis.jpg](../screenshots/android_r8_yeniden_acilis_afis.jpg) | — |

## Otomatik denetimler

```sh
cargo test --features ssv
cargo check --target aarch64-apple-ios
. sample/ndk-env.sh && cargo check --target aarch64-linux-android --features bevy/android-game-activity
```

Masaüstü testleri izin kapısını, ödüllü reklam döngüsünü, dolum olmadığında yeniden denemeyi, afiş göster/gizle akışını, ses ayarlarının bekletilmesini, SSV doğrulamasını ve README'deki Rust örneklerini kapsar.
