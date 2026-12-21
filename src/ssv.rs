//! Ödüllü reklam sunucu doğrulaması (SSV), sunucu tarafı. `ssv` özelliğiyle derlenir; oyun istemcisine girmez.
//!
//! Akış: oyun `AdsCore::set_reward_verification(oyuncu, veri)` çağırır → kullanıcı ödülü hak edince Google, AdMob
//! panelinde ödüllü birime girilen geri çağrı adresinize imzalı bir GET atar → sunucunuz sorgu dizgesini
//! [`verify`] ile doğrular ve ödülü kendi veritabanında verir. İstemcideki `RewardEarned` yalnız arayüz içindir.
//!
//! Sunucunun ayrıca yapması gerekenler: anahtarları [`KEYS_URL`]'den çekip önbelleklemek (bilinmeyen `key_id` gelince
//! yenilemek), aynı `transaction_id`'yi ikinci kez ödüllendirmemek, HTTP 200 dönmek (Google başarısızsa yeniden dener).

use std::fmt;

use base64::Engine;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;

/// Google'ın SSV doğrulama anahtarları (JSON). Döner; günde bir yenilemek yeterli.
pub const KEYS_URL: &str = "https://www.gstatic.com/admob/reward/verifier-keys.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SsvError {
    /// Anahtar JSON'u okunamadı.
    Keys(String),
    /// Sorguda `signature` / `key_id` yok ya da biçimi bozuk.
    Malformed(String),
    /// `key_id` bilinmiyor: anahtarları yeniden çekip bir kez daha deneyin.
    UnknownKey(u64),
    /// İmza tutmuyor: istek Google'dan değil ya da değiştirilmiş. Ödül vermeyin.
    BadSignature,
}
impl fmt::Display for SsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keys(e) => write!(f, "SSV anahtarları okunamadı: {e}"),
            Self::Malformed(e) => write!(f, "SSV sorgusu bozuk: {e}"),
            Self::UnknownKey(k) => write!(f, "SSV anahtarı bilinmiyor: {k}"),
            Self::BadSignature => write!(f, "SSV imzası geçersiz"),
        }
    }
}
impl std::error::Error for SsvError {}

/// [`KEYS_URL`]'den gelen anahtarlar.
#[derive(Clone)]
pub struct VerifierKeys { keys: Vec<(u64, VerifyingKey)> }

impl VerifierKeys {
    /// `{"keys":[{"keyId":…,"pem":"…","base64":"<SPKI DER>"}]}`
    pub fn from_json(json: &str) -> Result<Self, SsvError> {
        let v: serde_json::Value = serde_json::from_str(json).map_err(|e| SsvError::Keys(e.to_string()))?;
        let list = v["keys"].as_array().ok_or_else(|| SsvError::Keys("keys dizisi yok".into()))?;
        let mut keys = Vec::new();
        for k in list {
            let id = k["keyId"].as_u64().ok_or_else(|| SsvError::Keys("keyId yok".into()))?;
            let b64 = k["base64"].as_str().ok_or_else(|| SsvError::Keys("base64 yok".into()))?;
            let der = base64::engine::general_purpose::STANDARD.decode(b64).map_err(|e| SsvError::Keys(e.to_string()))?;
            let key = VerifyingKey::from_public_key_der(&der).map_err(|e| SsvError::Keys(e.to_string()))?;
            keys.push((id, key));
        }
        if keys.is_empty() { return Err(SsvError::Keys("anahtar yok".into())); }
        Ok(Self { keys })
    }
    pub fn contains(&self, key_id: u64) -> bool { self.keys.iter().any(|(k, _)| *k == key_id) }
}

/// Doğrulanmış ödül geri çağrısı. Dizgeler URL kodundan çözülmüştür.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RewardCallback {
    /// Oyunun `set_reward_verification` ile verdiği kullanıcı kimliği.
    pub user_id: String,
    pub custom_data: String,
    pub reward_item: String,
    pub reward_amount: i64,
    /// Tekil: aynısı ikinci kez gelirse ödül verilmez.
    pub transaction_id: String,
    pub ad_unit: String,
    pub ad_network: String,
    /// Google'ın milisaniye zaman damgası.
    pub timestamp_ms: u64,
    pub key_id: u64,
}

/// Geri çağrının ham sorgu dizgesini (`?` sonrası, URL kodu çözülmeden) doğrular.
/// Google imzayı `&signature=` öncesindeki kısma atar; `signature` ve `key_id` hep sondadır.
pub fn verify(query: &str, keys: &VerifierKeys) -> Result<RewardCallback, SsvError> {
    let query = query.strip_prefix('?').unwrap_or(query);
    let at = query.find("&signature=").ok_or_else(|| SsvError::Malformed("signature yok".into()))?;
    let (message, tail) = (&query[..at], &query[at + 1..]);
    let mut sig_b64 = None;
    let mut key_id = None;
    for (k, v) in pairs(tail) {
        match k {
            "signature" => sig_b64 = Some(v),
            "key_id" => key_id = Some(v.parse::<u64>().map_err(|_| SsvError::Malformed("key_id sayı değil".into()))?),
            _ => {}
        }
    }
    let (sig_b64, key_id) = (sig_b64.ok_or_else(|| SsvError::Malformed("signature boş".into()))?,
                             key_id.ok_or_else(|| SsvError::Malformed("key_id yok".into()))?);
    let key = keys.keys.iter().find(|(k, _)| *k == key_id).map(|(_, k)| k).ok_or(SsvError::UnknownKey(key_id))?;
    let der = base64::engine::GeneralPurpose::new(&base64::alphabet::URL_SAFE,
            base64::engine::GeneralPurposeConfig::new().with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent))
        .decode(sig_b64).map_err(|_| SsvError::Malformed("imza base64 değil".into()))?;
    let sig = Signature::from_der(&der).map_err(|_| SsvError::BadSignature)?;
    key.verify(message.as_bytes(), &sig).map_err(|_| SsvError::BadSignature)?;

    let mut r = RewardCallback { key_id, ..Default::default() };
    for (k, v) in pairs(message) {
        let v = decode(v);
        match k {
            "user_id" => r.user_id = v,
            "custom_data" => r.custom_data = v,
            "reward_item" => r.reward_item = v,
            "reward_amount" => r.reward_amount = v.parse().unwrap_or(0),
            "transaction_id" => r.transaction_id = v,
            "ad_unit" => r.ad_unit = v,
            "ad_network" => r.ad_network = v,
            "timestamp" => r.timestamp_ms = v.parse().unwrap_or(0),
            _ => {}
        }
    }
    Ok(r)
}

fn pairs(q: &str) -> impl Iterator<Item = (&str, &str)> {
    q.split('&').filter(|p| !p.is_empty()).map(|p| p.split_once('=').unwrap_or((p, "")))
}

/// application/x-www-form-urlencoded çözümü (`+` boşluk, `%XX` bayt).
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => match std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(v) => { out.push(v); i += 2; }
                None => out.push(b'%'),
            },
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::SigningKey;

    fn keys_for(sk: &SigningKey, id: u64) -> VerifierKeys {
        // SPKI DER = P-256 genel anahtar başlığı + sıkıştırılmamış nokta (Google'ın "base64" alanıyla aynı biçim)
        let mut der = vec![0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08,
                           0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00];
        der.extend_from_slice(sk.verifying_key().to_encoded_point(false).as_bytes());
        let b64 = base64::engine::general_purpose::STANDARD.encode(der);
        VerifierKeys::from_json(&format!(r#"{{"keys":[{{"keyId":{id},"pem":"-","base64":"{b64}"}}]}}"#)).unwrap()
    }
    fn signed(sk: &SigningKey, message: &str, id: u64) -> String {
        let sig: Signature = sk.sign(message.as_bytes());
        let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sig.to_der().as_bytes());
        format!("{message}&signature={b64}&key_id={id}")
    }

    #[test]
    fn verifies_google_shaped_callback_and_rejects_tampering() {
        let sk = SigningKey::from_slice(&[7u8; 32]).unwrap();
        let keys = keys_for(&sk, 3335741209);
        let msg = "ad_network=5450213213286189855&ad_unit=1234567890&custom_data=sand%C4%B1k+1&reward_amount=10\
                   &reward_item=coins&timestamp=1766140000000&transaction_id=abc123&user_id=oyuncu-42";
        let r = verify(&signed(&sk, msg, 3335741209), &keys).expect("geçerli imza");
        assert_eq!((r.user_id.as_str(), r.custom_data.as_str(), r.reward_amount, r.transaction_id.as_str()),
                   ("oyuncu-42", "sandık 1", 10, "abc123"));

        let forged = signed(&sk, msg, 3335741209).replace("reward_amount=10", "reward_amount=99");
        assert_eq!(verify(&forged, &keys), Err(SsvError::BadSignature), "değiştirilen miktar reddedilir");
        assert_eq!(verify(&signed(&sk, msg, 1), &keys), Err(SsvError::UnknownKey(1)));
        let other = SigningKey::from_slice(&[9u8; 32]).unwrap();
        assert_eq!(verify(&signed(&other, msg, 3335741209), &keys), Err(SsvError::BadSignature), "başka anahtarın imzası");
        assert!(matches!(verify(msg, &keys), Err(SsvError::Malformed(_))));
    }

    #[test]
    fn parses_googles_published_keys() {
        // 2026-12-19'da KEYS_URL'den alınan gerçek yanıt
        let json = r#"{"keys":[{"keyId":3335741209,"pem":"-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE+nzvoGqvDeB9+SzE6igTl7TyK4JB\nbglwir9oTcQta8NuG26ZpZFxt+F2NDk7asTE6/2Yc8i1ATcGIqtuS5hv0Q==\n-----END PUBLIC KEY-----","base64":"MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE+nzvoGqvDeB9+SzE6igTl7TyK4JBbglwir9oTcQta8NuG26ZpZFxt+F2NDk7asTE6/2Yc8i1ATcGIqtuS5hv0Q=="}]}"#;
        assert!(VerifierKeys::from_json(json).unwrap().contains(3335741209));
    }
}
