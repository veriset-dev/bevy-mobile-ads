# Reward verification (SSV)

**English** · [Türkçe](tr/odul-dogrulama.md)

The client-side `AdEvent::RewardEarned` event is produced on the player's device and can be tampered with. Rewards with real value (in-game currency, rankings, permanent items) should be granted through Google's **server-side verification** (SSV) callback.

## Flow

```text
 Game                    Google                        Your server
  │ set_reward_verification(player, data)
  │ rewarded ad is shown
  │ ─────────────────────► player earns the reward
  │                         │ signed GET ─────────────────► verify(query, keys)
  │                         │                               │ transaction_id already processed?
  │                         │ ◄──────────────── HTTP 200 ───┤ grant the reward in the database
  │ ◄──────────────── updated balance (the game's own API) ─┘
```

## 1. Callback URL in AdMob

In AdMob, open the rewarded ad unit's settings and enter your server's HTTPS URL under **Server-side verification**. Google sends a signed GET request to that URL for every reward.

## 2. Client: user identifier

```rust
use bevy_mobile_ads::prelude::*;

fn signed_in(ads: AdsCtl) {
    ads.set_reward_verification("player-42", "level=7");
}
```

- `user_id` and `custom_data` are passed to Google on every later rewarded show and come back to you in the callback.
- They are not sent when both are empty. Creating a new `AdsCore` clears the previous session's values.
- Do not send personal data; the game's own player ID is enough.

## 3. Server: signature verification

The verifier lives in the same crate behind the `ssv` feature. Add it to the server project without Bevy; **do not enable it in the game client**:

```toml
[dependencies]
bevy_mobile_ads = { git = "https://github.com/veriset-dev/bevy-mobile-ads", default-features = false, features = ["ssv"] }
```

```rust,ignore
use bevy_mobile_ads::ssv::{self, SsvError, VerifierKeys};

// Fetch the keys from KEYS_URL and cache them (refreshing once a day is enough).
let mut keys = VerifierKeys::from_json(&http_get(ssv::KEYS_URL)?)?;

// `query`: the request's raw query string (after `?`, not URL-decoded).
let reward = match ssv::verify(query, &keys) {
    Err(SsvError::UnknownKey(_)) => {
        // Google may have rotated its keys: refresh once and try again.
        keys = VerifierKeys::from_json(&http_get(ssv::KEYS_URL)?)?;
        ssv::verify(query, &keys)?
    }
    result => result?,
};

// Never grant the same transaction twice.
if !db.transaction_exists(&reward.transaction_id) {
    db.grant(&reward.user_id, &reward.reward_item, reward.reward_amount, &reward.transaction_id);
}
// Always return HTTP 200; Google retries failed responses.
```

### `RewardCallback` fields

| Field | Description |
|---|---|
| `user_id` | The ID the client passed to `set_reward_verification` |
| `custom_data` | The custom data the client passed |
| `reward_item`, `reward_amount` | The reward name and amount set on the AdMob unit |
| `transaction_id` | Unique transaction ID; store it for replay protection |
| `ad_unit`, `ad_network` | Ad unit and network |
| `timestamp_ms` | Google's timestamp (milliseconds) |
| `key_id` | The key that signed the callback |

### Errors

| `SsvError` | Meaning | What to do |
|---|---|---|
| `Keys` | The key JSON could not be read | Check the key URL and the network |
| `Malformed` | `signature` or `key_id` is missing or malformed | Reject the request |
| `UnknownKey` | `key_id` is not in the cache | Refresh the keys and try once more |
| `BadSignature` | The signature does not match: the request is not from Google or was altered | **Do not grant the reward** |

## Server responsibilities

1. Cache the keys and refresh them when an unknown key arrives.
2. Never grant a reward twice for the same `transaction_id`.
3. Return HTTP 200 for every successfully processed request.
4. Report the updated balance to the game through its own API; the client-side `RewardEarned` is only for UI feedback.

## Testing

Google's test ad units do not send SSV callbacks. The verifier is covered by the crate's unit tests with a callback signed in Google's format and with Google's published key file; an end-to-end test needs a live rewarded unit and a test device.
