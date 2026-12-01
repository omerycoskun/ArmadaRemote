// ArmadaRemote — at-rest sifreleme (v00 -> v01) migrasyon dogrulama testleri.
// Bu entegrasyon testi yalnizca PUBLIC API'yi kullanir; kutuphanenin ic (inline)
// birim testlerini derlemez. Calistirma:
//   cargo test -p hbb_common --test crypto_migration
use hbb_common::password_security::{
    decrypt_str_or_original, decrypt_vec_or_original, encrypt_str_or_original,
    encrypt_vec_or_original,
};

const MAX: usize = 128;

#[test]
fn v01_str_roundtrip() {
    let data = "Gizli Parola 123!";
    let enc = encrypt_str_or_original(data, "01", MAX);
    assert_eq!("01", &enc[..2], "surum on eki 01 olmali");
    let (dec, succ, store) = decrypt_str_or_original(&enc, "01");
    assert_eq!(data, dec);
    assert!(succ);
    assert!(!store);
}

#[test]
fn v01_vec_roundtrip() {
    let data: Vec<u8> = vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
    let enc = encrypt_vec_or_original(&data, "01", MAX);
    assert_eq!(b"01", &enc[..2]);
    let (dec, succ, _) = decrypt_vec_or_original(&enc, "01");
    assert_eq!(data, dec);
    assert!(succ);
}

#[test]
fn v01_random_nonce_no_reuse() {
    // KRITIK: ayni girdi iki kez sifrelenince FARKLI cikti (sifir-nonce hatasi giderildi).
    let data = "same-secret";
    let e1 = encrypt_str_or_original(data, "01", MAX);
    let e2 = encrypt_str_or_original(data, "01", MAX);
    assert_ne!(e1, e2, "v01 nonce yeniden kullaniyor!");
    assert_eq!(decrypt_str_or_original(&e1, "01").0, data);
    assert_eq!(decrypt_str_or_original(&e2, "01").0, data);
}

#[test]
fn v00_still_decrypts_and_flags_migration() {
    // Eski "00" verisi, guncel surum "01" iken hala cozulur + migrasyon icin isaretlenir.
    let old = encrypt_str_or_original("legacy", "00", MAX);
    assert_eq!("00", &old[..2]);
    let (dec, succ, store) = decrypt_str_or_original(&old, "01");
    assert_eq!("legacy", dec);
    assert!(succ);
    assert!(store, "eski surum -> otomatik yeniden-sifreleme (migrasyon) bayragi acik");

    let old = encrypt_vec_or_original(&[1, 2, 3, 4], "00", MAX);
    let (dec, succ, store) = decrypt_vec_or_original(&old, "01");
    assert_eq!(vec![1u8, 2, 3, 4], dec);
    assert!(succ);
    assert!(store);
}

#[test]
fn no_double_encrypt() {
    let e = encrypt_str_or_original("x", "01", MAX);
    assert_eq!(encrypt_str_or_original(&e, "01", MAX), e);
}

// ---- Surum "02" (Windows DPAPI) — yalnizca Windows'ta calisir ----
#[cfg(windows)]
#[test]
fn v02_dpapi_roundtrip() {
    let data = "DPAPI korumali gizli";
    let enc = encrypt_str_or_original(data, "02", MAX);
    // DPAPI kullanilabiliyorsa "02"; degilse guvenli sekilde "01"e duser (asla plaintext).
    assert!(&enc[..2] == "02" || &enc[..2] == "01", "beklenmedik surum: {}", &enc[..2]);
    let (dec, succ, _) = decrypt_str_or_original(&enc, "02");
    assert_eq!(data, dec);
    assert!(succ);
}

#[cfg(windows)]
#[test]
fn v02_random_nonce_no_reuse() {
    let data = "same-secret-02";
    let e1 = encrypt_str_or_original(data, "02", MAX);
    let e2 = encrypt_str_or_original(data, "02", MAX);
    assert_ne!(e1, e2, "v02 nonce yeniden kullaniyor!");
    assert_eq!(decrypt_str_or_original(&e1, "02").0, data);
    assert_eq!(decrypt_str_or_original(&e2, "02").0, data);
}

#[cfg(windows)]
#[test]
fn v01_migrates_to_v02() {
    // Eski v01 verisi, guncel surum "02" iken hala cozulur ve migrasyon icin isaretlenir.
    let old = encrypt_str_or_original("legacy01", "01", MAX);
    assert_eq!("01", &old[..2]);
    let (dec, succ, store) = decrypt_str_or_original(&old, "02");
    assert_eq!("legacy01", dec);
    assert!(succ);
    assert!(store, "v01 -> v02 migrasyon bayragi acik olmali");
}
