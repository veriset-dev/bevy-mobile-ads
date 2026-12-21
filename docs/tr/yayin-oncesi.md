# Yayın öncesi kontrol listesi

[English](../release-checklist.md) · **Türkçe**

Mağazaya göndermeden önce her platform için:

## AdMob

- [ ] AdMob'da uygulama oluşturuldu ve (yayından sonra) mağaza kaydına bağlandı.
- [ ] Her yuva için gerçek reklam birimleri oluşturuldu; kimlikler `AdUnit::new(android, ios)` içinde.
- [ ] Ödüllü birimlerde ödül adı ve miktarı girildi; değeri olan ödüller için SSV geri çağrı adresi tanımlandı ([Ödül doğrulama](odul-dogrulama.md)).
- [ ] **Gizlilik ve mesajlaşma** bölümünde GDPR mesajı yayımlandı.
- [ ] Engelleme ve içerik ayarları oyunun kitlesine uygun (aile oyunlarında hassas kategoriler kapalı).

## Kod

- [ ] Yayın derlemesinde `.with_test_mode(false)`.
- [ ] Ekibin telefonları `.with_test_devices([...])` listesinde ya da AdMob panelindeki test cihazları arasında.
- [ ] Yaş işlemi ve en yüksek içerik derecesi oyunun kitlesine göre ayarlandı ([Yaş ve içerik ayarları](kullanim.md#yaş-ve-içerik-ayarları)).
- [ ] Ayarlar ekranında, `consent().privacy_options_required` doğruyken "Gizlilik seçenekleri" düğmesi var.
- [ ] Reklam sesi oyunun ses ayarına bağlı (`set_app_muted`, `set_app_volume`).
- [ ] Oyun tam ekran reklam sırasında duruyor (`fullscreen_ad_showing`).
- [ ] Afiş oyunun düğmelerini örtmüyor (`banner_height`).
- [ ] `open_ad_inspector`, `open_debug_menu` ve `reset_consent` oyuncuya açık değil.

## Android

- [ ] Manifestte **gerçek** AdMob uygulama kimliği.
- [ ] GameActivity kullanılıyor.
- [ ] R8 ile küçültülmüş yayın derlemesi gerçek cihazda açılıyor ve reklam gösteriyor.

## iOS

- [ ] `Info.plist` içinde **gerçek** `GADApplicationIdentifier`.
- [ ] Google'ın tam `SKAdNetworkItems` listesi.
- [ ] ATT kullanılıyorsa `NSUserTrackingUsageDescription` metni ve App Store gizlilik bildirimi uyumlu.
- [ ] Rust kütüphanesi `staticlib`, `-ObjC` bayrağı açık.

## Gerçek cihazda son deneme

- [ ] İzin formu (AB bölgesi için `DebugGeography::Eea` ile)
- [ ] Afiş, geçiş ve ödüllü reklam; `RewardEarned` olayı
- [ ] Uygulama arka plana alınıp geri getirildiğinde reklamların durumu
