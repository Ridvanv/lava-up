//! RS256 (RSASSA-PKCS1-v1_5 with SHA-256) JWT assertions for the Google
//! OAuth2 service-account flow. The signature comes from `ring`, the process
//! crypto provider; this file only frames the JWT and reads the PEM key.

use anyhow::{Context, anyhow};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use ring::{
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair},
};
use serde::Serialize;

const PEM_BEGIN: &str = "-----BEGIN PRIVATE KEY-----";
const PEM_END: &str = "-----END PRIVATE KEY-----";
/// `{"alg":"RS256","typ":"JWT"}`, the only header this flow uses.
const HEADER: &str = r#"{"alg":"RS256","typ":"JWT"}"#;

/// Parses the service account's PKCS#8 PEM private key.
pub(super) fn signing_key(pem: &str) -> anyhow::Result<RsaKeyPair> {
    let body = pem
        .trim()
        .strip_prefix(PEM_BEGIN)
        .and_then(|rest| rest.trim_end().strip_suffix(PEM_END))
        .ok_or_else(|| anyhow!("private_key is not a PKCS#8 PEM key"))?;
    let base64: String = body
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let der = STANDARD
        .decode(base64)
        .context("private_key is not valid base64")?;
    RsaKeyPair::from_pkcs8(&der)
        .map_err(|rejected| anyhow!("private_key is not an RSA key: {rejected}"))
}

/// `base64url(header).base64url(claims).base64url(signature)`.
pub(super) fn sign_jwt(key: &RsaKeyPair, claims: &impl Serialize) -> anyhow::Result<String> {
    let claims = serde_json::to_vec(claims).context("cannot encode JWT claims")?;
    let signing_input = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(HEADER),
        URL_SAFE_NO_PAD.encode(claims)
    );
    let mut signature = vec![0; key.public().modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        signing_input.as_bytes(),
        &mut signature,
    )
    .map_err(|_| anyhow!("cannot sign JWT assertion"))?;
    Ok(format!(
        "{signing_input}.{}",
        URL_SAFE_NO_PAD.encode(signature)
    ))
}

#[cfg(test)]
mod tests {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};

    use super::{sign_jwt, signing_key};

    const TEST_KEY: &str = include_str!("../../../tests/fixtures/fcm_test_only_key.pem");

    #[test]
    fn assertions_verify_with_the_public_key() {
        let key = signing_key(TEST_KEY).unwrap();
        let jwt = sign_jwt(&key, &serde_json::json!({"iss": "push@example.com"})).unwrap();
        let parts: Vec<&str> = jwt.split('.').collect();
        assert_eq!(parts.len(), 3);
        let header = URL_SAFE_NO_PAD.decode(parts[0]).unwrap();
        assert_eq!(header, br#"{"alg":"RS256","typ":"JWT"}"#);
        let signature = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
        let public = UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, key.public().as_ref());
        let signed = format!("{}.{}", parts[0], parts[1]);
        public.verify(signed.as_bytes(), &signature).unwrap();
    }

    #[test]
    fn non_pem_keys_are_refused() {
        assert!(signing_key("not a key").is_err());
        assert!(
            signing_key("-----BEGIN PRIVATE KEY-----\n@@@\n-----END PRIVATE KEY-----").is_err()
        );
    }
}
