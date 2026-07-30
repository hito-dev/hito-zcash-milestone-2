#![allow(unexpected_cfgs)]
#![allow(non_snake_case)]
#![allow(dead_code)]
//use alloc::format;
use crate::alloc::string::ToString;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use base64ct::{Base64UrlUnpadded, Encoding};
use ciborium::value::Value;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;

#[cfg(feature = "persistent-state")]
use p256::pkcs8::EncodePrivateKey;
#[cfg(feature = "persistent-state")]
use rand_core::{OsRng, RngCore};
//use serde::{Deserialize, Serialize};
// use sha2::{Digest, Sha256};
use signature::Signer;
#[cfg(feature = "persistent-state")]
use std::fs;
#[cfg(feature = "persistent-state")]
use std::path::Path;

#[cfg(feature = "persistent-state")]
const STATE_PATH: &str = "webauthn_state.json";

// Hardcoded state (used when persistent-state feature is disabled)
#[cfg(not(feature = "persistent-state"))]
const HARDCODED_PRIV_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQglCPK4nQ/eE2pHkbg
ue2LJz9ui/Df525fujCfz8gJ3zyhRANCAATEdhhs5/tlSeeRR6vVTuEk77X4BpwD
XCft1wSB47IEN8feGTwWJINKUiqi8YyIfvmd+GHkxGL+nvjFneg8gnV9
-----END PRIVATE KEY-----";

#[cfg(not(feature = "persistent-state"))]
const HARDCODED_CRED_ID: &str = "uWHdImZOVBBWC4ho6c1W9_LBKcfp1qRIPSs_oGy8bWQ";

#[cfg(not(feature = "persistent-state"))]
const HARDCODED_SIGN_COUNT: u32 = 0;

fn b64u_enc(bytes: &[u8]) -> String {
    //URL_SAFE_NO_PAD.encode(bytes)
    Base64UrlUnpadded::encode_string(bytes)
}

fn b64u_dec(s: &str) -> Result<Vec<u8>, String> {
    //URL_SAFE_NO_PAD
    //    .decode(s.as_bytes())
    //    .map_err(|e| format!("base64url decode failed: {e}"))
    Base64UrlUnpadded::decode_vec(s)
        .map_err(|e| format!("base64url decode failed: {e}"))
}

// fn sha256(bytes: &[u8]) -> [u8; 32] {
//     let mut h = Sha256::new();
//     h.update(bytes);
//     let out = h.finalize();
//     let mut arr = [0u8; 32];
//     arr.copy_from_slice(&out);
//     arr
// }

fn rp_id_hash(rp_id: &str) -> [u8; 32] {
    libcrypt0_sys::sha::sha256(rp_id.as_bytes())
}

fn guess_origin(rp_id: &str) -> String {
    if rp_id == "localhost" || rp_id == "127.0.0.1" {
        "http://localhost".to_string()
    } else {
        format!("https://{rp_id}")
    }
}

fn client_data_json(typ: &str, challenge: &[u8], origin: &str) -> Vec<u8> {
    let cd = serde_json::json!({
        "type": typ,
        "challenge": b64u_enc(challenge),
        "origin": origin,
        "crossOrigin": false
    });
    serde_json::to_vec(&cd).expect("clientDataJSON serialize")
}

/// COSE_Key for P-256 ES256:
/// {1:2, 3:-7, -1:1, -2:x, -3:y}
fn cose_key_from_pub(sk: &SigningKey) -> Vec<u8> {
    let vk = sk.verifying_key();
    let ep = vk.to_encoded_point(false);
    let x = ep.x().expect("x").to_vec();
    let y = ep.y().expect("y").to_vec();

    let v = Value::Map(vec![
        (Value::Integer(1.into()), Value::Integer(2.into())), // kty=EC2
        (Value::Integer(3.into()), Value::Integer((-7).into())), // alg=ES256
        (Value::Integer((-1).into()), Value::Integer(1.into())), // crv=P-256
        (Value::Integer((-2).into()), Value::Bytes(x)),
        (Value::Integer((-3).into()), Value::Bytes(y)),
    ]);

    let mut out = Vec::new();
    ciborium::ser::into_writer(&v, &mut out).expect("cbor cose key");
    out
}

fn make_authdata_get(rp_id: &str, sign_count: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(32 + 1 + 4);
    out.extend_from_slice(&rp_id_hash(rp_id));
    out.push(0x01); // UP
    out.extend_from_slice(&sign_count.to_be_bytes());
    out
}

fn make_authdata_create(origin: &str, cred_id: &[u8], sk: &SigningKey, sign_count: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&rp_id_hash(origin));
    out.push(0x41); // UP | AT
    out.extend_from_slice(&sign_count.to_be_bytes());

    //out.extend_from_slice(&[0u8; 16]); // AAGUID
    out.extend_from_slice(&[
        0x41, 0x70, 0xF1, 0xD0, 0x3D, 0x71, 0x4C, 0x64, 0xA6, 0xC1, 0x4B, 0x9E, 0x7A, 0x9C, 0x0D,
        0x52,
    ]);
    let len_u16: u16 = cred_id.len().try_into().expect("cred_id too long");
    out.extend_from_slice(&len_u16.to_be_bytes());
    out.extend_from_slice(cred_id);

    let cose = cose_key_from_pub(sk);
    out.extend_from_slice(&cose);
    out
}

//#[derive(Serialize, Deserialize)]
//struct StateFile {
//    priv_pem: String,
//    credId: String, // b64u
//    signCount: u32,
//}

struct State {
    sk: SigningKey,
    cred_id: Vec<u8>,
    sign_count: u32,
}

#[cfg(feature = "persistent-state")]
fn save_state(st: &State) -> Result<(), String> {
    let pem = st
        .sk
        .to_pkcs8_pem(p256::pkcs8::LineEnding::LF)
        .map_err(|e| format!("pkcs8 pem encode: {e}"))?
        .to_string();

    let sf = StateFile {
        priv_pem: pem,
        credId: b64u_enc(&st.cred_id),
        signCount: st.sign_count,
    };

    let json = serde_json::to_vec_pretty(&sf).map_err(|e| format!("state json: {e}"))?;
    fs::write(STATE_PATH, json).map_err(|e| format!("write state: {e}"))?;
    Ok(())
}

#[cfg(not(feature = "persistent-state"))]
fn save_state(_st: &State) -> Result<(), String> {
    // No-op when using hardcoded state
    Ok(())
}

#[cfg(feature = "persistent-state")]
fn load_state() -> Result<State, String> {
    if Path::new(STATE_PATH).exists() {
        let bytes = fs::read(STATE_PATH).map_err(|e| format!("read state: {e}"))?;
        let sf: StateFile =
            serde_json::from_slice(&bytes).map_err(|e| format!("parse state: {e}"))?;
        let sk = SigningKey::from_pkcs8_pem(&sf.priv_pem)
            .map_err(|e| format!("pkcs8 pem decode: {e}"))?;
        let cred_id = b64u_dec(&sf.credId)?;
        Ok(State {
            sk,
            cred_id,
            //sign_count: sf.signCount.max(1),
            sign_count: 0,
        })
    } else {
        let sk = SigningKey::random(&mut OsRng);
        let mut cred_id = vec![0u8; 32];
        OsRng.fill_bytes(&mut cred_id);

        let st = State {
            sk,
            cred_id,
            //sign_count: 1,
            sign_count: 0,
        };
        save_state(&st)?;
        Ok(st)
    }
}

#[cfg(not(feature = "persistent-state"))]
fn load_state() -> Result<State, String> {
    let sk = SigningKey::from_pkcs8_pem(HARDCODED_PRIV_PEM)
        .map_err(|e| format!("pkcs8 pem decode: {e}"))?;
    let cred_id = b64u_dec(HARDCODED_CRED_ID)?;

    Ok(State {
        sk,
        cred_id,
        sign_count: HARDCODED_SIGN_COUNT,
    })
}

fn ok_line(payload_json: &[u8]) -> String {
    //format!("OK:{}", b64u_enc(payload_json))
    //payload_json
    // return json as string
    //format!("OK:{}", core::str::from_utf8(payload_json).unwrap_or(""))
    format!("{}", core::str::from_utf8(payload_json).unwrap_or(""))
}

pub fn err_line(code: &str, msg: &str) -> String {
    //format!("ERR:{code}:{}", b64u_enc(msg.as_bytes()))
    //format!("ERR:{code}:{}", b64u_enc(msg.as_bytes()))
    // return as json string {"error": {"code": code, "message": msg}}
    format!(
        r#"{{"error": {{"code": "{}", "message": "{}"}}}}"#,
        code, msg
    )
}

//#[derive(Clone)]
pub enum Request {
    Create { user_id: String },
    Get { allowed: Vec<Vec<u8>> },
}

impl Request {
    pub fn get_users(&self) -> Vec<&str> {
        match self {
            Request::Get { allowed } => allowed
                .iter()
                .filter_map(|data| {
                    let segment = data.split(|&b| b == 0x1F).next()?;
                    core::str::from_utf8(segment).ok()
                })
                .collect(),
            _ => vec![],
        }
    }
}

pub fn parse_request_line(line: &str) -> Result<(Request, String, String, Vec<u8>), String> {
    let mut parts: Vec<&str> = line.trim().split('\x1F').collect();
    if parts.len() < 4 {
        parts = line.trim().split('␟').collect();
        if parts.len() < 4 {
            return Err("Bad request".to_string());
        }
    }
    let op = parts[0];
    let rp_id = parts[1].to_string();
    let origin = parts[2].to_string();
    let challenge = b64u_dec(parts[3])?;

    match op {
        "webauthn.create" => {
            if parts.len() < 5 {
                return Err("Create request missing user_id and user_display_name".to_string());
            }
            let user_id = parts[4].to_string();
            Ok((Request::Create { user_id }, rp_id, origin, challenge))
        }
        "webauthn.get" => {
            let mut allowed = Vec::new();
            if parts.len() >= 5 && !parts[4].is_empty() {
                for tok in parts[4].split(",") {
                    if !tok.is_empty() {
                        allowed.push(b64u_dec(tok)?);
                    }
                }
            }
            Ok((Request::Get { allowed }, rp_id, origin, challenge))
        }
        _ => Err("Unknown op".to_string()),
    }
}

fn handle_create(
    rp_id: &str,
    origin: &str,
    challenge: &[u8],
    user_id: &str,
) -> Result<Vec<u8>, String> {
    let st = load_state()?;
    //let origin = guess_origin(rp_id);

    let cred_id = format!("{}\x1F{}\x1F{}", user_id, rp_id, origin)
        .as_bytes()
        .to_vec();
    //let cred_id = &st.cred_id;

    let cdj = client_data_json("webauthn.create", challenge, &origin);
    //let auth_data = make_authdata_create(rp_id, &st.cred_id, &st.sk, st.sign_count);
    let auth_data = make_authdata_create(&rp_id, &cred_id, &st.sk, st.sign_count);

    let att_obj = Value::Map(vec![
        (Value::Text("fmt".into()), Value::Text("none".into())),
        (Value::Text("attStmt".into()), Value::Map(vec![])),
        (
            Value::Text("authData".into()),
            Value::Bytes(auth_data.clone()),
        ),
    ]);
    let mut att_bytes = Vec::new();
    ciborium::ser::into_writer(&att_obj, &mut att_bytes).map_err(|e| format!("cbor: {e}"))?;

    // signCount unchanged on create (matches your python behavior)
    save_state(&st)?;

    let cred_b64u = b64u_enc(&cred_id);

    let payload = serde_json::json!({
        "id": cred_b64u,
        "rawId_b64u": cred_b64u,
        "type": "public-key",
        "response": {
            "clientDataJSON_b64u": b64u_enc(&cdj),
            "attestationObject_b64u": b64u_enc(&att_bytes),
            "authenticatorData_b64u": b64u_enc(&auth_data),
        },
        "clientExtensionResults": {}
    });

    serde_json::to_vec(&payload).map_err(|e| format!("json: {e}"))
}

fn handle_get(
    rp_id: &str,
    origin: &str,
    challenge: &[u8],
    allowed_ids: &[Vec<u8>],
    index: usize,
) -> Result<Vec<u8>, String> {
    let mut st = load_state()?;
    //let origin = guess_origin(rp_id);

    //if !allowed_ids.is_empty() && !allowed_ids.iter().any(|x| x == &st.cred_id) {
    //return Err("Credential not in allowCredentials".to_string());
    //}
    if allowed_ids.is_empty() || allowed_ids.len() < index {
        return Err("Credential not in allowCredentials".to_string());
    }

    let allowed_cred_id = &allowed_ids[index];

    //st.sign_count = st.sign_count.saturating_add(1).max(1);
    st.sign_count = 0;

    let cdj = client_data_json("webauthn.get", challenge, &origin);
    let auth_data = make_authdata_get(rp_id, st.sign_count);

    let client_hash = libcrypt0_sys::sha::sha256(&cdj);
    let mut to_sign = Vec::with_capacity(auth_data.len() + 32);
    to_sign.extend_from_slice(&auth_data);
    to_sign.extend_from_slice(&client_hash);

    let sig: Signature = st.sk.sign(&to_sign);
    let sig_der = sig.to_der();

    save_state(&st)?;

    let payload = serde_json::json!({
        //"id": b64u_enc(&st.cred_id),
        //"rawId_b64u": b64u_enc(&st.cred_id),
        "id": b64u_enc(&allowed_cred_id),
        "rawId_b64u": b64u_enc(&allowed_cred_id),
        "type": "public-key",
        "response": {
            "clientDataJSON_b64u": b64u_enc(&cdj),
            "authenticatorData_b64u": b64u_enc(&auth_data),
            "signature_b64u": b64u_enc(sig_der.as_bytes()),
            "userHandle": serde_json::Value::Null
        },
        "clientExtensionResults": {}
    });

    serde_json::to_vec(&payload).map_err(|e| format!("json: {e}"))
}

/// Public entrypoint: takes a single request line (no trailing newline),
/// returns full response line: OK:... or ERR:...
pub fn handle_request_line(line: &str, index: usize) -> String {
    match parse_request_line(line) {
        Ok((kind, rp_id, origin, challenge)) => {
            let res = match kind {
                Request::Create { user_id } => handle_create(&rp_id, &origin, &challenge, &user_id),
                Request::Get { allowed } => {
                    handle_get(&rp_id, &origin, &challenge, &allowed, index)
                }
            };
            match res {
                Ok(payload) => ok_line(&payload),
                Err(e) => err_line("InternalError", &e),
            }
        }
        Err(e) => err_line("InternalError", &e),
    }
}

//pub fn handle_request(req: WebauthnRequest, rp_id: String, challenge: Vec<u8>) -> String {
//    let res = match kind {
//        WebauthnRequest::Create { user_id, user_display_name } =>
//            handle_create(&rp_id, &challenge, &user_id, &user_display_name),
//        WebauthnRequest::Get { allowed } =>
//            handle_get(&rp_id, &challenge, &allowed),
//    };
//    match res {
//        Ok(payload) => ok_line(&payload),
//        Err(e) => err_line("InternalError", &e),
//    }
//}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn make_pretty(json: &str) -> String {
        let value: Value = serde_json::from_str(json).unwrap();
        serde_json::to_string_pretty(&value).unwrap()
    }

    #[test]
    fn test_handle_get() {
        let request = concat!(
            "webauthn.get␟webauthn.io␟https://webauthn.io␟",
            "pCbJGiYbrxPXyZsaB0WMFVbE4B_p8Bi2WOdzpG9bTQyKuvOhTlZQUVz6gJ4aLCI9AYF7YYzIib6Xrnl766p91w␟",
            "bWlrZUBoaXRvLnh5eh93ZWJhdXRobi5pbx9odHRwczovL3dlYmF1dGhuLmlv",
        );
        let expected = make_pretty(
            r#"
          {
            "clientExtensionResults": {},
            "id": "bWlrZUBoaXRvLnh5eh93ZWJhdXRobi5pbx9odHRwczovL3dlYmF1dGhuLmlv",
            "rawId_b64u": "bWlrZUBoaXRvLnh5eh93ZWJhdXRobi5pbx9odHRwczovL3dlYmF1dGhuLmlv",
            "response": {
              "authenticatorData_b64u": "dKbqkhPJnC90siSSsyDPQCYqlMGpUKA5fyklC2CEHvABAAAAAA",
              "clientDataJSON_b64u": "eyJjaGFsbGVuZ2UiOiJwQ2JKR2lZYnJ4UFh5WnNhQjBXTUZWYkU0Ql9wOEJpMldPZHpwRzliVFF5S3V2T2hUbFpRVVZ6NmdKNGFMQ0k5QVlGN1lZeklpYjZYcm5sNzY2cDkxdyIsImNyb3NzT3JpZ2luIjpmYWxzZSwib3JpZ2luIjoiaHR0cHM6Ly93ZWJhdXRobi5pbyIsInR5cGUiOiJ3ZWJhdXRobi5nZXQifQ",
              "signature_b64u": "MEUCIB7OF0gOVvp19D3nofc-R3A62hDxCYkWz_txjZgM18qJAiEAvd8cUY2H67NT8boD5LqEdLXdZ3I24dC1UK0-f-X09sQ",
              "userHandle": null
            },
            "type": "public-key"
          }
        "#,
        );
        assert_eq!(make_pretty(&handle_request_line(&request, 0)), expected);
    }

    #[test]
    fn test_handle_create() {
        let request = concat!(
            "webauthn.create␟webauthn.io␟https://webauthn.io␟",
            "Qt1kevzU-E4NGr0g-uxDc4CqWI2xgb2DBKo0U6PTrqc3fvczoMJ1WNf6-xP8ZDQjLk1uPGqNP8cfHNNIlkwziA␟",
            "mike@hito.xyz",
        );
        let expected = make_pretty(
            r#"
          {
            "clientExtensionResults": {},
            "id": "bWlrZUBoaXRvLnh5eh93ZWJhdXRobi5pbx9odHRwczovL3dlYmF1dGhuLmlv",
            "rawId_b64u": "bWlrZUBoaXRvLnh5eh93ZWJhdXRobi5pbx9odHRwczovL3dlYmF1dGhuLmlv",
            "response": {
              "attestationObject_b64u": "o2NmbXRkbm9uZWdhdHRTdG10oGhhdXRoRGF0YVixdKbqkhPJnC90siSSsyDPQCYqlMGpUKA5fyklC2CEHvBBAAAAAEFw8dA9cUxkpsFLnnqcDVIALW1pa2VAaGl0by54eXofd2ViYXV0aG4uaW8faHR0cHM6Ly93ZWJhdXRobi5pb6UBAgMmIAEhWCDEdhhs5_tlSeeRR6vVTuEk77X4BpwDXCft1wSB47IENyJYIMfeGTwWJINKUiqi8YyIfvmd-GHkxGL-nvjFneg8gnV9",
               "authenticatorData_b64u": "dKbqkhPJnC90siSSsyDPQCYqlMGpUKA5fyklC2CEHvBBAAAAAEFw8dA9cUxkpsFLnnqcDVIALW1pa2VAaGl0by54eXofd2ViYXV0aG4uaW8faHR0cHM6Ly93ZWJhdXRobi5pb6UBAgMmIAEhWCDEdhhs5_tlSeeRR6vVTuEk77X4BpwDXCft1wSB47IENyJYIMfeGTwWJINKUiqi8YyIfvmd-GHkxGL-nvjFneg8gnV9",
              "clientDataJSON_b64u": "eyJjaGFsbGVuZ2UiOiJRdDFrZXZ6VS1FNE5HcjBnLXV4RGM0Q3FXSTJ4Z2IyREJLbzBVNlBUcnFjM2Z2Y3pvTUoxV05mNi14UDhaRFFqTGsxdVBHcU5QOGNmSE5OSWxrd3ppQSIsImNyb3NzT3JpZ2luIjpmYWxzZSwib3JpZ2luIjoiaHR0cHM6Ly93ZWJhdXRobi5pbyIsInR5cGUiOiJ3ZWJhdXRobi5jcmVhdGUifQ"
            },
            "type": "public-key"
          }
        "#,
        );
        assert_eq!(make_pretty(&handle_request_line(&request, 0)), expected);
    }

    #[test]
    fn test_handle_create_coinbase() {
        let request = concat!(
            "webauthn.create␟coinbase.com␟",
            "3GCPrB-3mSy3FAqlAWfS7SYBG0rRtam3QnGairthjqI␟",
            "ZTgxM2E0MTUtMDAzNC01YzRkLTlmN2QtODMyNjhkZDk0Yjky␟",
            "company@coinbase.com",
        );
        let expected = make_pretty(
            r#"
          {
            "clientExtensionResults": {},
            "id": "Y29tcGFueUBjb2luYmFzZS5jb20fY29pbmJhc2UuY29tHzNHQ1ByQi0zbVN5M0ZBcWxBV2ZTN1NZQkcwclJ0YW0zUW5HYWlydGhqcUk",
            "rawId_b64u": "Y29tcGFueUBjb2luYmFzZS5jb20fY29pbmJhc2UuY29tHzNHQ1ByQi0zbVN5M0ZBcWxBV2ZTN1NZQkcwclJ0YW0zUW5HYWlydGhqcUk",
            "response": {
              "attestationObject_b64u": "o2NmbXRkbm9uZWdhdHRTdG10oGhhdXRoRGF0YVjR4n1htOmd4O2YFjyzi3r5M8ZmXlUJ6EkINwVYE3eOI2pBAAAAAEFw8dA9cUxkpsFLnnqcDVIATWNvbXBhbnlAY29pbmJhc2UuY29tH2NvaW5iYXNlLmNvbR8zR0NQckItM21TeTNGQXFsQVdmUzdTWUJHMHJSdGFtM1FuR2FpcnRoanFJpQECAyYgASFYIMR2GGzn-2VJ55FHq9VO4STvtfgGnANcJ-3XBIHjsgQ3Ilggx94ZPBYkg0pSKqLxjIh--Z34YeTEYv6e-MWd6DyCdX0",
              "authenticatorData_b64u": "4n1htOmd4O2YFjyzi3r5M8ZmXlUJ6EkINwVYE3eOI2pBAAAAAEFw8dA9cUxkpsFLnnqcDVIATWNvbXBhbnlAY29pbmJhc2UuY29tH2NvaW5iYXNlLmNvbR8zR0NQckItM21TeTNGQXFsQVdmUzdTWUJHMHJSdGFtM1FuR2FpcnRoanFJpQECAyYgASFYIMR2GGzn-2VJ55FHq9VO4STvtfgGnANcJ-3XBIHjsgQ3Ilggx94ZPBYkg0pSKqLxjIh--Z34YeTEYv6e-MWd6DyCdX0",
              "clientDataJSON_b64u": "eyJjaGFsbGVuZ2UiOiJaVGd4TTJFME1UVXRNREF6TkMwMVl6UmtMVGxtTjJRdE9ETXlOamhrWkRrMFlqa3kiLCJjcm9zc09yaWdpbiI6ZmFsc2UsIm9yaWdpbiI6IjNHQ1ByQi0zbVN5M0ZBcWxBV2ZTN1NZQkcwclJ0YW0zUW5HYWlydGhqcUkiLCJ0eXBlIjoid2ViYXV0aG4uY3JlYXRlIn0"
            },
            "type": "public-key"
          }
        "#,
        );
        assert_eq!(make_pretty(&handle_request_line(&request, 0)), expected);
    }
}
