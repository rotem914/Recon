//! The small things a sign-in needs, all Windows' own (the plan's 3.14; step S5.16): random
//! bytes, SHA-256, the URL-safe base64 Google's flow is written in, and a secret kept for
//! this user of this computer.
//!
//! The kept secret is a file Windows encrypts under the user's own key (DPAPI): another
//! user of the computer, or the file carried to another computer, reads nothing from it.
//! It is the plan's second choice of the two; the first, the Credential Manager, would put
//! a line of Recon's among the user's own saved passwords.

use std::path::Path;

use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{
    BCryptGenRandom, BCryptHash, CryptProtectData, CryptUnprotectData, BCRYPT_SHA256_ALG_HANDLE,
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

/// Bytes nobody can guess, from Windows.
pub fn random(count: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![0u8; count];
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.is_ok() {
        Ok(bytes)
    } else {
        Err(format!("Windows gave no random bytes: {status:?}"))
    }
}

pub fn sha256(bytes: &[u8]) -> Result<[u8; 32], String> {
    let mut hash = [0u8; 32];
    let status = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash) };
    if status.is_ok() {
        Ok(hash)
    } else {
        Err(format!("Windows did not hash: {status:?}"))
    }
}

/// Base64 in the alphabet that is safe in an address, with no padding.
pub fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = u32::from(chunk[0]) << 16
            | u32::from(*chunk.get(1).unwrap_or(&0)) << 8
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..=chunk.len() {
            text.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    text
}

/// A text as it stands in an address or a form: everything but letters, digits and four
/// marks as percent and two hex digits.
pub fn percent(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The reverse, for what comes back in an address. A plus is a space there.
pub fn unpercent(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| {
            bytes
                .get(at)
                .and_then(|b| (*b as char).to_digit(16))
                .map(|d| d as u8)
        };
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push(high << 4 | low);
                i += 3;
            }
            (b'+', _, _) => {
                out.push(b' ');
                i += 1;
            }
            (byte, _, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    }
}

/// Takes what Windows handed back and frees Windows' copy.
unsafe fn taken(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if out.pbData.is_null() {
        return Vec::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
    let _ = unsafe { LocalFree(Some(HLOCAL(out.pbData.cast()))) };
    bytes
}

/// Writes a secret to a file only this user of this computer can read back.
pub fn keep(file: &Path, secret: &[u8]) -> Result<(), String> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &blob(secret),
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    .map_err(|err| format!("Windows did not protect the sign-in: {err}"))?;
    let sealed = unsafe { taken(out) };
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|err| format!("{} could not be created: {err}", folder.display()))?;
    }
    crate::store::write_atomic(file, &sealed)
}

/// Reads it back; none when there is no file, or when Windows will not open it for this
/// user.
pub fn kept(file: &Path) -> Option<Vec<u8>> {
    let sealed = std::fs::read(file).ok()?;
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &blob(&sealed),
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    .ok()?;
    Some(unsafe { taken(out) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_and_the_base64_are_the_known_ones() {
        // RFC 7636's own example: this verifier gives this challenge.
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = base64url(&sha256(verifier.as_bytes()).expect("a hash"));
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_eq!(base64url(b""), "");
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
    }

    #[test]
    fn an_address_takes_a_text_and_gives_it_back() {
        let text = "Recon 2026-12-30 16.09.mp4 & שלום/x=1+2";
        let coded = percent(text);
        assert!(coded
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~%".contains(&b)));
        assert_eq!(unpercent(&coded), text);
        assert_eq!(unpercent("a+b%20c%zz"), "a b c%zz");
    }

    #[test]
    fn random_bytes_differ_and_a_kept_secret_comes_back_and_is_not_on_the_disk_as_itself() {
        let (a, b) = (random(32).expect("bytes"), random(32).expect("bytes"));
        assert_ne!(a, b);
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("secret-test")
            .join("kept.bin");
        let _ = std::fs::remove_file(&file);
        let secret = b"1//a-refresh-token-that-is-not-one";
        keep(&file, secret).expect("kept");
        let on_disk = std::fs::read(&file).expect("the file");
        assert!(!on_disk
            .windows(secret.len())
            .any(|window| window == secret.as_slice()));
        assert_eq!(kept(&file).as_deref(), Some(secret.as_slice()));
        let _ = std::fs::remove_file(&file);
        assert_eq!(kept(&file), None);
    }
}
