use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand_core::OsRng;
use sha2::{Digest, Sha256};

use crate::error::{CoreError, Result};

/// Computes the hex-encoded SHA-256 digest of a byte slice.
pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// Streams a reader to compute its hex-encoded SHA-256 digest and byte length.
pub fn sha256_reader<R: Read>(mut reader: R) -> Result<(String, u64)> {
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hex::encode(hasher.finalize()), total))
}

/// Computes the hex-encoded SHA-256 digest and size of a file.
pub fn sha256_file(path: &Path) -> Result<(String, u64)> {
    let file = File::open(path)?;
    sha256_reader(BufReader::new(file))
}

/// Generates a new Ed25519 keypair, returning `(private_hex, public_hex)`.
pub fn generate_keypair() -> (String, String) {
    let signing_key = SigningKey::generate(&mut OsRng);
    let verifying_key = signing_key.verifying_key();
    (
        hex::encode(signing_key.to_bytes()),
        hex::encode(verifying_key.to_bytes()),
    )
}

/// Signs `data` with a hex-encoded 32-byte Ed25519 private key.
pub fn sign_bytes(private_hex: &str, data: &[u8]) -> Result<String> {
    let raw = hex::decode(private_hex.trim())?;
    let bytes: [u8; 32] = raw
        .try_into()
        .map_err(|_| CoreError::Crypto("private key must be 32 bytes".into()))?;
    let signing_key = SigningKey::from_bytes(&bytes);
    let sig = signing_key.sign(data);
    Ok(hex::encode(sig.to_bytes()))
}

/// Verifies an Ed25519 signature over `data` using a hex-encoded 32-byte public key.
pub fn verify_signature(public_hex: &str, data: &[u8], signature_hex: &str) -> Result<()> {
    let pub_raw = hex::decode(public_hex.trim())?;
    let pub_bytes: [u8; 32] = pub_raw
        .try_into()
        .map_err(|_| CoreError::Crypto("public key must be 32 bytes".into()))?;
    let verifying_key = VerifyingKey::from_bytes(&pub_bytes)
        .map_err(|e| CoreError::Crypto(format!("invalid public key: {e}")))?;

    let sig_raw = hex::decode(signature_hex.trim())?;
    let sig_bytes: [u8; 64] = sig_raw
        .try_into()
        .map_err(|_| CoreError::Crypto("signature must be 64 bytes".into()))?;
    let signature = Signature::from_bytes(&sig_bytes);

    verifying_key
        .verify(data, &signature)
        .map_err(|e| CoreError::Crypto(format!("signature verification failed: {e}")))
}

/// Formats a short display fingerprint (e.g. `ed25519:9f4a…c21e`) from a hex public key.
pub fn key_fingerprint(public_hex: &str) -> Option<String> {
    let trimmed = public_hex.trim();
    if trimmed.len() >= 8 {
        Some(format!(
            "ed25519:{}…{}",
            &trimmed[..4],
            &trimmed[trimmed.len() - 4..]
        ))
    } else {
        None
    }
}
