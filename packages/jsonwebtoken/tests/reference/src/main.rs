//! Reads the asks that tests/driver.bmb reads and answers them with the origin.
//! The origin takes the time from the clock: an ask with a time is answered as
//! if it were now, so the time in it must be the present one.
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde_json::value::RawValue;
use std::io::{Read, Write};

fn say(key: &[u8], time: &str, who: &str, by: &str, token: &[u8]) -> Vec<u8> {
    let key = match DecodingKey::from_secret(key) {
        Ok(k) => k,
        Err(_) => return b"key".to_vec(),
    };
    let mut plain = Validation::new(Algorithm::HS256);
    plain.required_spec_claims.clear();
    plain.validate_exp = false;
    plain.validate_aud = false;
    let text = match decode::<Box<RawValue>>(token, &key, &plain) {
        Ok(t) => t.claims.get().as_bytes().to_vec(),
        Err(e) => {
            return match e.kind() {
                ErrorKind::InvalidToken => "parts",
                ErrorKind::Base64(_) => "text",
                ErrorKind::Json(_) => "json",
                ErrorKind::InvalidAlgorithm => "method",
                ErrorKind::InvalidSignature => "signature",
                _ => "other",
            }
            .into()
        }
    };
    let passes = |v: &Validation| decode::<Box<RawValue>>(token, &key, v).map(|_| ());
    let mut out = b"ok ".to_vec();
    let mut words = time.splitn(2, ' ');
    out.push(match words.next().unwrap().parse::<u64>() {
        Err(_) => b'-',
        Ok(_) => {
            let mut v = plain.clone();
            v.required_spec_claims.insert("exp".into());
            v.validate_exp = true;
            v.validate_nbf = true;
            v.leeway = words.next().and_then(|w| w.parse().ok()).unwrap_or(0);
            match passes(&v).map_err(|e| e.into_kind()) {
                Ok(()) => b'+',
                Err(ErrorKind::MissingRequiredClaim(_)) => b'=',
                Err(ErrorKind::InvalidClaimFormat(_)) => b'?',
                Err(ErrorKind::ExpiredSignature) => b'>',
                Err(ErrorKind::ImmatureSignature) => b'<',
                Err(_) => b'!',
            }
        }
    });
    let mut v = plain.clone();
    v.validate_aud = true;
    v.required_spec_claims.insert("aud".into());
    v.set_audience(&[who]);
    out.push(if passes(&v).is_ok() { b'A' } else { b'.' });
    let mut v = plain;
    v.required_spec_claims.insert("iss".into());
    v.set_issuer(&[by]);
    out.push(if passes(&v).is_ok() { b'I' } else { b'.' });
    out.push(b' ');
    out.extend(text);
    out
}

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let mut out = Vec::new();
    for ask in s.split(|b| *b == 30).filter(|a| !a.is_empty()) {
        let f: Vec<&[u8]> = ask.splitn(6, |b| *b == b'\n').collect();
        if f.len() == 6 {
            let t = |k: usize| std::str::from_utf8(f[k]).unwrap_or("");
            if f[0].is_empty() {
                let claims: Box<RawValue> = serde_json::from_slice(f[5]).unwrap();
                match EncodingKey::from_secret(f[1]) {
                    Ok(k) => out.extend(encode(&Header::default(), &claims, &k).unwrap().into_bytes()),
                    Err(_) => out.extend(b"key"),
                }
            } else {
                out.extend(say(f[1], t(2), t(3), t(4), f[5]));
            }
        }
        out.push(30);
    }
    std::io::stdout().write_all(&out).unwrap();
}
