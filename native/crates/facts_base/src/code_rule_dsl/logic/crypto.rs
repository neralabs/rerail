//! `.rerail`'s `@ed25519_ok(key_hex, message, sig_b64)`: the detached Ed25519 check W's `verify_ed25519` SQL function
//! made over signed allowlists (d627273f6 `code_rule_dsl/crypto.rs`, its `verifies`, kept as it was): a 64-digit hex
//! public key, the message's UTF-8 bytes, a standard (padded) base64 signature of at most 128 characters, and
//! `verify_strict`. Anything malformed is a failed check, never an error.
use base64::Engine as _;
use ed25519_dalek::{Signature, VerifyingKey};

pub fn ed25519_ok(public_key: &str, message: &str, signature: &str) -> bool {
    if public_key.len() != 64 || signature.len() > 128 {
        return false;
    }
    let mut bytes = [0u8; 32];
    for (to, from) in bytes.iter_mut().zip(public_key.as_bytes().as_chunks::<2>().0) {
        let hex = |c: u8| match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        };
        let (Some(high), Some(low)) = (hex(from[0]), hex(from[1])) else {
            return false;
        };
        *to = high * 16 + low;
    }
    let Ok(key) = VerifyingKey::from_bytes(&bytes) else {
        return false;
    };
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(signature) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&bytes) else {
        return false;
    };
    key.verify_strict(message.as_bytes(), &signature).is_ok()
}

/// The delta twins' `ed25519_ok` (`rerail_delta_twins::functions`, R13) is this crate's.
#[cfg(test)]
mod twin_tests {
    use base64::Engine as _;
    use ed25519_dalek::{Signer as _, SigningKey};
    use rerail_delta_twins::functions::{Arg, F, Out, Value, call};

    fn twin(key: &str, message: &str, signature: &str) -> bool {
        let args = [Arg::Text(key.as_bytes()), Arg::Text(message.as_bytes()), Arg::Text(signature.as_bytes())];
        match call(F::Ed25519Ok, &args, &mut Out::count()) {
            Some(Value::Number(n)) => n == 1,
            other => panic!("{other:?}"),
        }
    }

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    /// Keys and messages drawn, each signed and then broken every way `verify_strict` checks: a bit of the key, the
    /// message, `R` or `s`; `s + ℓ`; `R` and `A` of small order; `A` written past p; keys no point; base64 unpadded,
    /// with trailing bits, or not base64; upper-case hex.
    #[test]
    fn the_twins_ed25519_ok_is_this_crates() {
        let b64 = base64::engine::general_purpose::STANDARD;
        let check = |k: &str, m: &str, s: &str| assert_eq!(twin(k, m, s), super::ed25519_ok(k, m, s), "{k} {m:?} {s}");
        // The eight points of small order: y = 1, -1, 0 (x = ±sqrt(-1)), and four of order 8, each with either sign.
        let small: Vec<[u8; 32]> = [
            "0100000000000000000000000000000000000000000000000000000000000000",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000080",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
        ]
        .iter()
        .map(|h| core::array::from_fn(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()))
        .collect();
        for p in &small {
            assert!(ed25519_dalek::VerifyingKey::from_bytes(p).is_ok_and(|a| a.is_weak()), "{}", hex(p));
        }
        let l: [u8; 32] = core::array::from_fn(|i| rerail_delta_twins::functions::ED_L[i] as u8);
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for round in 0..60 {
            let seed: [u8; 32] = core::array::from_fn(|_| next() as u8);
            let key = SigningKey::from_bytes(&seed);
            let a = key.verifying_key().to_bytes();
            let message: String = (0..(next() % 300) as usize).map(|_| char::from(b' ' + (next() % 95) as u8)).collect();
            let sig = key.sign(message.as_bytes()).to_bytes();
            let (k, s) = (hex(&a), b64.encode(sig));
            check(&k, &message, &s);
            check(&k.to_uppercase(), &message, &s);
            check(&k, &format!("{message}."), &s);
            for bit in [0, 7, 100, 255, 256, 300, 511] {
                let mut bad = sig;
                bad[bit / 8] ^= 1 << (bit % 8);
                check(&k, &message, &b64.encode(bad));
                let mut ka = a;
                ka[(bit / 8) % 32] ^= 1 << (bit % 8);
                check(&hex(&ka), &message, &s);
            }
            // `s + ℓ`, the same scalar unreduced.
            let mut sl = sig;
            let mut carry = 0u16;
            for i in 0..32 {
                let v = u16::from(sl[32 + i]) + u16::from(l[i]) + carry;
                sl[32 + i] = v as u8;
                carry = v >> 8;
            }
            check(&k, &message, &b64.encode(sl));
            // R or A of small order.
            let p = &small[round % small.len()];
            let mut sr = sig;
            sr[..32].copy_from_slice(p);
            check(&k, &message, &b64.encode(sr));
            check(&hex(p), &message, &s);
            // A's y written plus p, where it fits in 255 bits.
            let mut big = a;
            let mut carry = 0u16;
            let p_bytes: [u8; 32] = core::array::from_fn(|i| if i == 0 { 0xed } else if i == 31 { 0x7f } else { 0xff });
            for i in 0..31 {
                let v = u16::from(big[i]) + u16::from(p_bytes[i]) + carry;
                big[i] = v as u8;
                carry = v >> 8;
            }
            let top = u16::from(big[31] & 0x7f) + 0x7f + carry;
            if top < 0x80 {
                big[31] = (big[31] & 0x80) | top as u8;
                check(&hex(&big), &message, &s);
            }
            // Drawn keys (about half no point), drawn signatures, broken base64.
            let ka: [u8; 32] = core::array::from_fn(|_| next() as u8);
            let sa: [u8; 64] = core::array::from_fn(|_| next() as u8);
            check(&hex(&ka), &message, &b64.encode(sa));
            check(&k, &message, s.trim_end_matches('='));
            check(&k, &message, &format!("{}{}==", &s[..85], if s.as_bytes()[85] == b'A' { 'B' } else { 'A' }));
            check(&k, &message, &format!("{}*{}", &s[..40], &s[41..]));
            check(&k, &message, &format!("{s}="));
            check(&k[..62], &message, &s);
            check(&format!("{}g{}", &k[..10], &k[11..]), &message, &s);
        }
        // RFC 8032's test 1: the empty message.
        let k = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
        let s = "5VZDAMNgrHKQhuLMgG6CioSHfx645dl02HPgZSJJAVVfuIIVkKM7rMYeOXAc+bRr0lv18FlbviRlUUFDjnoQCw==";
        assert!(twin(k, "", s));
        check(k, "", s);
    }
}
