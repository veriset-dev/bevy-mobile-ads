# Ödül doğrulama (SSV)

[English](../reward-verification.md) · **Türkçe**

İstemcideki `AdEvent::RewardEarned` olayı oyuncunun cihazında üretilir ve değiştirilebilir. Değeri olan ödüller (oyun parası, sıralama, kalıcı eşyalar) Google'ın **sunucu taraflı doğrulama** (server-side verification, SSV) geri çağrısıyla verilmelidir.

## Akış

```text
 Oyun                    Google                        Sizin sunucunuz
  │ set_reward_verification(oyuncu, veri)
  │ ödüllü reklam gösterilir
  │ ─────────────────────► oyuncu ödülü hak eder
  │                         │ imzalı GET ────────────────► verify(sorgu, anahtarlar)
  │                         │                               │ transaction_id daha önce işlendi mi?
  │                         │ ◄──────────────── HTTP 200 ───┤ ödülü veritabanında ver
  │ ◄──────────────── güncel bakiye (oyunun kendi API'si) ──┘
```

## 1. AdMob panelinde geri çağrı adresi

AdMob'da ödüllü reklam biriminin ayarlarında **Sunucu tarafı doğrulama** bölümüne sunucunuzun HTTPS adresini girin. Google bu adrese her ödülde imzalı bir GET isteği atar.

## 2. İstemci: kullanıcı kimliği

```rust
use bevy_mobile_ads::prelude::*;

fn oturum_acildi(ads: AdsCtl) {
    ads.set_reward_verification("oyuncu-42", "seviye=7");
}
```

- `user_id` ve `custom_data`, sonraki bütün ödüllü gösterimlerde Google'a verilir ve geri çağrıda size döner.
- İkisi de boşsa gönderilmez. Yeni bir `AdsCore` oluşturulduğunda önceki oturumun değerleri silinir.
- Kişisel veri göndermeyin; oyunun kendi oyuncu kimliği yeterlidir.

## 3. Sunucu: imza doğrulama

Doğrulayıcı aynı paketin `ssv` özelliğindedir. Sunucu projesinde Bevy olmadan ekleyin; **oyun istemcisinde açmayın**:

```toml
[dependencies]
bevy_mobile_ads = { git = "https://github.com/veriset-dev/bevy-mobile-ads", default-features = false, features = ["ssv"] }
```

```rust,ignore
use bevy_mobile_ads::ssv::{self, SsvError, VerifierKeys};

// Anahtarları KEYS_URL'den çekin ve önbellekleyin (günde bir yenilemek yeterli).
let mut keys = VerifierKeys::from_json(&http_get(ssv::KEYS_URL)?)?;

// `sorgu`: isteğin ham sorgu dizgesi (`?` sonrası, URL kodu çözülmeden).
let odul = match ssv::verify(sorgu, &keys) {
    Err(SsvError::UnknownKey(_)) => {
        // Google anahtarları döndürmüş olabilir: bir kez yenileyip yeniden deneyin.
        keys = VerifierKeys::from_json(&http_get(ssv::KEYS_URL)?)?;
        ssv::verify(sorgu, &keys)?
    }
    sonuc => sonuc?,
};

// Aynı işlem ikinci kez gelirse ödül vermeyin.
if !veritabani.islem_var_mi(&odul.transaction_id) {
    veritabani.odul_ver(&odul.user_id, &odul.reward_item, odul.reward_amount, &odul.transaction_id);
}
// Her durumda HTTP 200 dönün; Google başarısız yanıtı yeniden dener.
```

### `RewardCallback` alanları

| Alan | Açıklama |
|---|---|
| `user_id` | İstemcinin `set_reward_verification` ile verdiği kimlik |
| `custom_data` | İstemcinin verdiği özel veri |
| `reward_item`, `reward_amount` | AdMob'da birime girilen ödül adı ve miktarı |
| `transaction_id` | Tekil işlem kimliği; tekrar koruması için saklayın |
| `ad_unit`, `ad_network` | Reklam birimi ve ağı |
| `timestamp_ms` | Google'ın zaman damgası (milisaniye) |
| `key_id` | İmzayı atan anahtar |

### Hatalar

| `SsvError` | Anlamı | Ne yapmalı |
|---|---|---|
| `Keys` | Anahtar JSON'u okunamadı | Anahtar adresini ve ağı kontrol edin |
| `Malformed` | `signature` ya da `key_id` yok veya bozuk | İsteği reddedin |
| `UnknownKey` | `key_id` önbellekte yok | Anahtarları yenileyip bir kez daha deneyin |
| `BadSignature` | İmza tutmuyor: istek Google'dan değil ya da değiştirilmiş | **Ödül vermeyin** |

## Sunucunun sorumlulukları

1. Anahtarları önbelleklemek ve bilinmeyen anahtar gelince yenilemek.
2. Aynı `transaction_id` için ikinci kez ödül vermemek.
3. Başarıyla işlenen her istekte HTTP 200 dönmek.
4. Oyuna güncel bakiyeyi kendi API'si üzerinden bildirmek; istemcideki `RewardEarned` yalnız arayüz geri bildirimi içindir.

## Test

Google'ın test reklam birimleri SSV geri çağrısı göndermez. Doğrulayıcı, paketin birim testlerinde Google biçiminde imzalanmış bir geri çağrıyla ve Google'ın yayımladığı gerçek anahtar dosyasıyla denenmiştir; uçtan uca deneme için gerçek bir ödüllü birim ve test cihazı gerekir.
