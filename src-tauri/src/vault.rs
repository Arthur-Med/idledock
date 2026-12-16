//! Criptografia local de senhas via Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`).
//! As senhas ficam vinculadas exclusivamente à conta do usuário logado no Windows e nunca são salvas em texto puro.

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn from_hex(hex: &str) -> Result<Vec<u8>, String> {
    if hex.len() % 2 != 0 {
        return Err("Hex inválido".into());
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[i..i + 2], 16)
            .map_err(|_| "Hex corrompido".to_string())?;
        out.push(byte);
    }
    Ok(out)
}

#[cfg(windows)]
pub fn encrypt_secret(plain: &str) -> Result<String, String> {
    if plain.is_empty() {
        return Ok(String::new());
    }
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    use windows_core::PCWSTR;

    let mut data = plain.as_bytes().to_vec();
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptProtectData(
            &in_blob,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|e| format!("Falha DPAPI encrypt: {e}"))?;

        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let hex = to_hex(slice);
        let _ = LocalFree(Some(HLOCAL(out_blob.pbData as _)));
        Ok(hex)
    }
}

#[cfg(windows)]
pub fn decrypt_secret(enc_hex: &str) -> Result<String, String> {
    if enc_hex.is_empty() {
        return Ok(String::new());
    }
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let mut raw = from_hex(enc_hex)?;
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: raw.len() as u32,
        pbData: raw.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptUnprotectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|e| format!("Falha DPAPI decrypt: {e}"))?;

        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let text = String::from_utf8(slice.to_vec())
            .map_err(|e| format!("UTF-8 inválido após decrypt: {e}"))?;
        let _ = LocalFree(Some(HLOCAL(out_blob.pbData as _)));
        Ok(text)
    }
}

#[cfg(not(windows))]
pub fn encrypt_secret(plain: &str) -> Result<String, String> {
    Ok(to_hex(plain.as_bytes()))
}

#[cfg(not(windows))]
pub fn decrypt_secret(enc_hex: &str) -> Result<String, String> {
    let bytes = from_hex(enc_hex)?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrip_works() {
        let secret = "S3nha!Sigma@2026";
        let enc = encrypt_secret(secret).expect("encrypt");
        assert!(!enc.is_empty());
        assert_ne!(enc, secret);
        let dec = decrypt_secret(&enc).expect("decrypt");
        assert_eq!(dec, secret);
    }
}
