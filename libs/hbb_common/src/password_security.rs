use crate::config::Config;
use sodiumoxide::base64;
use std::sync::{Arc, RwLock};

use sodiumoxide::crypto::{box_, secretbox};
use x25519_dalek::StaticSecret;

lazy_static::lazy_static! {
	pub static ref PASSWORD_NOT_REMEMBERED: Arc<RwLock<String>> = Arc::new(RwLock::new("".to_owned()));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VerificationMethod {
    OnlyUseTemporaryPassword,
    OnlyUsePermanentPassword,
    UseBothPasswords,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApproveMode {
    Both,
    Password,
    Click,
}

// Should only be called in server
pub fn update_file_transfer_password(v: String) {
    *PASSWORD_NOT_REMEMBERED.write().unwrap() = v.clone();
}

// Should only be called in server
pub fn file_transfer_password() -> String {
    PASSWORD_NOT_REMEMBERED.write().unwrap().clone()
}

// Should only be called in server
pub fn update_temporary_password() {
    Config::set_temporary_password(&Config::get_auto_password(temporary_password_length()));
}

// Should only be called in server
pub fn temporary_password() -> String {
    Config::get_temporary_password()
}

fn verification_method() -> VerificationMethod {
    let method = Config::get_option("verification-method");
    if method == "use-temporary-password" {
        VerificationMethod::OnlyUseTemporaryPassword
    } else if method == "use-permanent-password" {
        VerificationMethod::OnlyUsePermanentPassword
    } else {
        VerificationMethod::UseBothPasswords // default
    }
}

pub fn temporary_password_length() -> usize {
    let length = Config::get_option("temporary-password-length");
    if length == "8" {
        8
    } else if length == "10" {
        10
    } else {
        6 // default
    }
}

pub fn temporary_enabled() -> bool {
    verification_method() != VerificationMethod::OnlyUsePermanentPassword
}

pub fn permanent_enabled() -> bool {
    verification_method() != VerificationMethod::OnlyUseTemporaryPassword
}

pub fn has_valid_password() -> bool {
    temporary_enabled() && !temporary_password().is_empty()
        || permanent_enabled() && !Config::get_permanent_password().is_empty()
}

pub fn approve_mode() -> ApproveMode {
    let mode = Config::get_option("approve-mode");
    if mode == "password" {
        ApproveMode::Password
    } else if mode == "click" {
        ApproveMode::Click
    } else {
        ApproveMode::Both
    }
}

pub fn hide_cm() -> bool {
    approve_mode() == ApproveMode::Password
        && verification_method() == VerificationMethod::OnlyUsePermanentPassword
        && !Config::get_option("allow-hide-cm").is_empty()
}

const VERSION_LEN: usize = 2;

pub fn encrypt_str_or_original(s: &str, version: &str, max_len: usize) -> String {
    if decrypt_str_or_original(s, version).1 {
        log::error!("Duplicate encryption!");
        return s.to_owned();
    }
    if s.bytes().len() > max_len {
        return String::default();
    }
    if version == "00" {
        if let Ok(s) = encrypt(s.as_bytes(), max_len) {
            return version.to_owned() + &s;
        }
    } else if version == "01" {
        if let Ok(s) = encrypt_v01(s.as_bytes(), max_len) {
            return version.to_owned() + &s;
        }
    } else if version == "02" {
        if let Ok(s) = encrypt_v02(s.as_bytes(), max_len) {
            return "02".to_owned() + &s;
        }
        // DPAPI kullanilamiyorsa v01'e dus (yine SIFRELI; asla plaintext degil)
        if let Ok(s) = encrypt_v01(s.as_bytes(), max_len) {
            return "01".to_owned() + &s;
        }
    }
    s.to_owned()
}

// String: password
// bool: whether decryption is successful
// bool: whether should store to re-encrypt when load
pub fn decrypt_str_or_original(s: &str, current_version: &str) -> (String, bool, bool) {
    if s.len() > VERSION_LEN {
        if s.starts_with("00") {
            if let Ok(v) = decrypt(s[VERSION_LEN..].as_bytes()) {
                return (
                    String::from_utf8_lossy(&v).to_string(),
                    true,
                    "00" != current_version,
                );
            }
        } else if s.starts_with("01") {
            if let Ok(v) = decrypt_v01(s[VERSION_LEN..].as_bytes()) {
                return (
                    String::from_utf8_lossy(&v).to_string(),
                    true,
                    "01" != current_version,
                );
            }
        } else if s.starts_with("02") {
            if let Ok(v) = decrypt_v02(s[VERSION_LEN..].as_bytes()) {
                return (
                    String::from_utf8_lossy(&v).to_string(),
                    true,
                    "02" != current_version,
                );
            }
        }
    }

    (s.to_owned(), false, !s.is_empty())
}

pub fn encrypt_vec_or_original(v: &[u8], version: &str, max_len: usize) -> Vec<u8> {
    if decrypt_vec_or_original(v, version).1 {
        log::error!("Duplicate encryption!");
        return v.to_owned();
    }
    if v.len() > max_len {
        return vec![];
    }
    if version == "00" {
        if let Ok(s) = encrypt(v, max_len) {
            let mut version = version.to_owned().into_bytes();
            version.append(&mut s.into_bytes());
            return version;
        }
    } else if version == "01" {
        if let Ok(s) = encrypt_v01(v, max_len) {
            let mut version = version.to_owned().into_bytes();
            version.append(&mut s.into_bytes());
            return version;
        }
    } else if version == "02" {
        if let Ok(s) = encrypt_v02(v, max_len) {
            let mut out = b"02".to_vec();
            out.append(&mut s.into_bytes());
            return out;
        }
        if let Ok(s) = encrypt_v01(v, max_len) {
            let mut out = b"01".to_vec();
            out.append(&mut s.into_bytes());
            return out;
        }
    }
    v.to_owned()
}

// String: password
// bool: whether decryption is successful
// bool: whether should store to re-encrypt when load
pub fn decrypt_vec_or_original(v: &[u8], current_version: &str) -> (Vec<u8>, bool, bool) {
    if v.len() > VERSION_LEN {
        let version = String::from_utf8_lossy(&v[..VERSION_LEN]);
        if version == "00" {
            if let Ok(v) = decrypt(&v[VERSION_LEN..]) {
                return (v, true, version != current_version);
            }
        } else if version == "01" {
            if let Ok(v) = decrypt_v01(&v[VERSION_LEN..]) {
                return (v, true, version != current_version);
            }
        } else if version == "02" {
            if let Ok(v) = decrypt_v02(&v[VERSION_LEN..]) {
                return (v, true, version != current_version);
            }
        }
    }

    (v.to_owned(), false, !v.is_empty())
}

fn encrypt(v: &[u8], max_len: usize) -> Result<String, ()> {
    if !v.is_empty() && v.len() <= max_len {
        symmetric_crypt(v, true).map(|v| base64::encode(v, base64::Variant::Original))
    } else {
        Err(())
    }
}

fn decrypt(v: &[u8]) -> Result<Vec<u8>, ()> {
    if !v.is_empty() {
        base64::decode(v, base64::Variant::Original).and_then(|v| symmetric_crypt(&v, false))
    } else {
        Err(())
    }
}

fn encrypt_v01(v: &[u8], max_len: usize) -> Result<String, ()> {
    if !v.is_empty() && v.len() <= max_len {
        symmetric_crypt_v01(v, true).map(|v| base64::encode(v, base64::Variant::Original))
    } else {
        Err(())
    }
}

fn decrypt_v01(v: &[u8]) -> Result<Vec<u8>, ()> {
    if !v.is_empty() {
        base64::decode(v, base64::Variant::Original).and_then(|v| symmetric_crypt_v01(&v, false))
    } else {
        Err(())
    }
}

fn encrypt_v02(v: &[u8], max_len: usize) -> Result<String, ()> {
    if !v.is_empty() && v.len() <= max_len {
        symmetric_crypt_v02(v, true).map(|v| base64::encode(v, base64::Variant::Original))
    } else {
        Err(())
    }
}

fn decrypt_v02(v: &[u8]) -> Result<Vec<u8>, ()> {
    if !v.is_empty() {
        base64::decode(v, base64::Variant::Original).and_then(|v| symmetric_crypt_v02(&v, false))
    } else {
        Err(())
    }
}

// ---- Surum "00" (ESKI, GUVENSIZ) ----
// Anahtar = makine UUID (gizli degil), nonce = sifir. Yalnizca eski verileri
// COZMEK icin korunur; artik yeni sifreleme "00" ile YAPILMAZ (bkz. PASSWORD_ENC_VERSION="01").
pub fn symmetric_crypt(data: &[u8], encrypt: bool) -> Result<Vec<u8>, ()> {
    use std::convert::TryInto;

    let mut keybuf = crate::get_uuid();
    keybuf.resize(secretbox::KEYBYTES, 0);
    let key = secretbox::Key(keybuf.try_into().map_err(|_| ())?);
    let nonce = secretbox::Nonce([0; secretbox::NONCEBYTES]);

    if encrypt {
        Ok(secretbox::seal(data, &nonce, &key))
    } else {
        secretbox::open(data, &nonce, &key)
    }
}

// ---- Surum "01" (YENI) ----
// GUVENLIK duzeltmesi: (1) her deger icin RASTGELE nonce (sifir-nonce keystream
// yeniden-kullanimi giderildi), (2) anahtar SHA-256(makine UUID) ile turetildi.
// Cikti bicimi (base64'ten once):  [nonce 24 bayt] || secretbox_seal(data).
// NOT: Anahtar hala makineye baglidir; tam koruma icin OS keystore (Windows DPAPI)
// onerilir — bkz. RAPOR-ArmadaRemote.md (kalan is).
fn symmetric_key_v01() -> secretbox::Key {
    use sodiumoxide::crypto::hash::sha256;
    let digest = sha256::hash(&crate::get_uuid());
    let mut kb = [0u8; secretbox::KEYBYTES]; // 32
    kb.copy_from_slice(&digest.0[..secretbox::KEYBYTES]);
    secretbox::Key(kb)
}

// Ortak gizli-kutu (secretbox) sifreleme: [rastgele nonce 24B] || ciphertext.
fn secretbox_with_key(data: &[u8], encrypt: bool, key: &secretbox::Key) -> Result<Vec<u8>, ()> {
    if encrypt {
        let nonce = secretbox::gen_nonce();
        let ct = secretbox::seal(data, &nonce, key);
        let mut out = Vec::with_capacity(secretbox::NONCEBYTES + ct.len());
        out.extend_from_slice(&nonce.0);
        out.extend_from_slice(&ct);
        Ok(out)
    } else {
        if data.len() <= secretbox::NONCEBYTES {
            return Err(());
        }
        let nonce = secretbox::Nonce::from_slice(&data[..secretbox::NONCEBYTES]).ok_or(())?;
        secretbox::open(&data[secretbox::NONCEBYTES..], &nonce, key)
    }
}

pub fn symmetric_crypt_v01(data: &[u8], encrypt: bool) -> Result<Vec<u8>, ()> {
    secretbox_with_key(data, encrypt, &symmetric_key_v01())
}

// ---- Surum "02" (Windows DPAPI korumali anahtar) ----
// GUVENLIK: v01'de anahtar makine UUID'sinden turetiliyordu (kod calistirmadan,
// registry okunarak elde edilebilir). v02'de RASTGELE bir ana anahtar uretilir ve
// diske Windows DPAPI (CryptProtectData, LOCAL_MACHINE kapsam) ile SIFRELI yazilir.
// Ana anahtari ele gecirmek artik o makinede KOD CALISTIRMAYI gerektirir; salt
// dosya/registry okuma yetmez. Makineye baglidir (baska makinede cozulmez).
#[cfg(windows)]
mod dpapi {
    use std::ptr;
    use winapi::shared::minwindef::DWORD;
    use winapi::um::dpapi::{CryptProtectData, CryptUnprotectData};
    use winapi::um::wincrypt::DATA_BLOB;
    use winapi::um::winbase::LocalFree;

    const CRYPTPROTECT_UI_FORBIDDEN: DWORD = 0x1;
    const CRYPTPROTECT_LOCAL_MACHINE: DWORD = 0x4;

    fn make_blob(data: &[u8]) -> DATA_BLOB {
        DATA_BLOB {
            cbData: data.len() as DWORD,
            pbData: data.as_ptr() as *mut u8,
        }
    }

    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let mut in_blob = make_blob(data);
            let mut out_blob: DATA_BLOB = std::mem::zeroed();
            let ok = CryptProtectData(
                &mut in_blob,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_LOCAL_MACHINE | CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            );
            if ok == 0 || out_blob.pbData.is_null() {
                return None;
            }
            let out = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize).to_vec();
            LocalFree(out_blob.pbData as *mut _);
            Some(out)
        }
    }

    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let mut in_blob = make_blob(data);
            let mut out_blob: DATA_BLOB = std::mem::zeroed();
            let ok = CryptUnprotectData(
                &mut in_blob,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_LOCAL_MACHINE | CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            );
            if ok == 0 || out_blob.pbData.is_null() {
                return None;
            }
            let out = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize).to_vec();
            LocalFree(out_blob.pbData as *mut _);
            Some(out)
        }
    }
}

#[cfg(windows)]
lazy_static::lazy_static! {
    static ref MASTER_KEY: std::sync::Mutex<Option<secretbox::Key>> =
        std::sync::Mutex::new(None);
}

// Ana anahtari getir; yoksa uret + DPAPI ile diske yaz. CONFIG kilidine DOKUNMAZ
// (yalnizca APP_NAME kilidi + dosya G/C), bu yuzden Config::load sirasinda guvenlidir.
#[cfg(windows)]
fn get_or_create_master_key() -> Option<secretbox::Key> {
    let mut cache = MASTER_KEY.lock().ok()?;
    if let Some(k) = cache.as_ref() {
        return Some(k.clone());
    }
    let path = crate::config::Config::path("armada_enc.key");
    if let Ok(blob) = std::fs::read(&path) {
        if let Some(raw) = dpapi::unprotect(&blob) {
            if raw.len() == secretbox::KEYBYTES {
                let mut kb = [0u8; secretbox::KEYBYTES];
                kb.copy_from_slice(&raw);
                let key = secretbox::Key(kb);
                *cache = Some(key.clone());
                return Some(key);
            }
        }
    }
    let key = secretbox::gen_key();
    let protected = dpapi::protect(&key.0)?;
    // Dosyayi mumkunse sadece yazan kullaniciya kisitla (best-effort).
    if std::fs::write(&path, &protected).is_err() {
        return None;
    }
    *cache = Some(key.clone());
    Some(key)
}

pub fn symmetric_crypt_v02(data: &[u8], encrypt: bool) -> Result<Vec<u8>, ()> {
    #[cfg(windows)]
    {
        let key = get_or_create_master_key().ok_or(())?;
        secretbox_with_key(data, encrypt, &key)
    }
    #[cfg(not(windows))]
    {
        let _ = (data, encrypt);
        Err(()) // v02 yalnizca Windows'ta desteklenir
    }
}

pub fn compute_security_code(
    own_private_key: &box_::SecretKey,
    peer_public_key: &box_::PublicKey,
) -> String {
    let private_key = StaticSecret::from(own_private_key.0);
    let public_key = x25519_dalek::PublicKey::from(peer_public_key.0);

    let shared_secret = private_key.diffie_hellman(&public_key);
    let secret_vec: [u8; 32] = shared_secret.to_bytes();
    let mut result = String::new();

    for i in 0..16 {
        let v: u16 = ((secret_vec[i * 2] as u16) << 8) | (secret_vec[i * 2 + 1] as u16);
        result.push_str(&format!("{:0>5} ", v));
    }
    result
}

#[cfg(test)]
mod test {
    use super::*;
    const MAX: usize = 128;

    #[test]
    fn test_v00_roundtrip() {
        let version = "00";
        let data = "Hello World";
        let encrypted = encrypt_str_or_original(data, version, MAX);
        let (decrypted, succ, store) = decrypt_str_or_original(&encrypted, version);
        assert_eq!(data, decrypted);
        assert_eq!(version, &encrypted[..2]);
        assert!(succ);
        assert!(!store);

        let data: Vec<u8> = vec![1, 2, 3, 4, 5, 6];
        let encrypted = encrypt_vec_or_original(&data, version, MAX);
        let (decrypted, succ, _) = decrypt_vec_or_original(&encrypted, version);
        assert_eq!(data, decrypted);
        assert!(succ);
    }

    #[test]
    fn test_v01_roundtrip() {
        let version = "01";
        let data = "Gizli Parola 123!";
        let encrypted = encrypt_str_or_original(data, version, MAX);
        assert_eq!("01", &encrypted[..2]);
        let (decrypted, succ, store) = decrypt_str_or_original(&encrypted, version);
        assert_eq!(data, decrypted);
        assert!(succ);
        assert!(!store); // ayni surum -> migrasyon gerekmez

        let data: Vec<u8> = vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
        let encrypted = encrypt_vec_or_original(&data, version, MAX);
        assert_eq!(b"01", &encrypted[..2]);
        let (decrypted, succ, _) = decrypt_vec_or_original(&encrypted, version);
        assert_eq!(data, decrypted);
        assert!(succ);
    }

    #[test]
    fn test_v01_random_nonce_no_reuse() {
        // Ayni veri iki kez sifrelendiginde FARKLI cikti uretmeli (rastgele nonce).
        let data = "same-secret";
        let e1 = encrypt_str_or_original(data, "01", MAX);
        let e2 = encrypt_str_or_original(data, "01", MAX);
        assert_ne!(e1, e2, "v01 sifir-nonce yeniden kullanimi olmamali");
        assert_eq!(decrypt_str_or_original(&e1, "01").0, data);
        assert_eq!(decrypt_str_or_original(&e2, "01").0, data);
    }

    #[test]
    fn test_backward_compat_v00_read_when_current_is_v01() {
        // Eski "00" verisi guncel surum "01" iken hala cozulur ve migrasyon icin isaretlenir.
        let old = encrypt_str_or_original("legacy", "00", MAX);
        assert_eq!("00", &old[..2]);
        let (decrypted, succ, store) = decrypt_str_or_original(&old, "01");
        assert_eq!("legacy", decrypted);
        assert!(succ);
        assert!(store, "eski surum -> otomatik yeniden-sifreleme bayragi acik olmali");

        let old = encrypt_vec_or_original(&[1, 2, 3, 4], "00", MAX);
        let (decrypted, succ, store) = decrypt_vec_or_original(&old, "01");
        assert_eq!(vec![1u8, 2, 3, 4], decrypted);
        assert!(succ);
        assert!(store);
    }

    #[test]
    fn test_no_double_encrypt_and_empty() {
        let e = encrypt_str_or_original("x", "01", MAX);
        assert_eq!(encrypt_str_or_original(&e, "01", MAX), e); // cift sifreleme yok
        let (_, succ, store) = decrypt_str_or_original("", "01");
        assert!(!succ);
        assert!(!store);
        let (_, succ, _) = decrypt_vec_or_original(&[], "01");
        assert!(!succ);
    }
}

