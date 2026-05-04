use aes_gcm::{
    Aes256Gcm, Key, KeyInit, Nonce,
    aead::{AeadMut, OsRng, rand_core::RngCore},
};
use anyhow::{Ok, Result, anyhow};
use argon2::{Argon2, Params};
use zeroize::Zeroizing;

pub const SALT_LEN: usize = 32;
pub const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;

const MEM_COST: u32 = 65_536;
const TIME_COST: u32 = 3;
const PARALLELISM: u32 = 1;

pub struct SessionKey(Zeroizing<[u8; KEY_LEN]>);

impl SessionKey {
    pub fn from_pin_and_salt(pin: &str, salt: &[u8; SALT_LEN]) -> Result<Self> {
        Self::derive(pin, salt)
    }

    pub fn new_from_pin(pin: &str) -> Result<(Self, [u8; SALT_LEN])> {
        let mut salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);
        let key = Self::derive(pin, &salt)?;
        Ok((key, salt))
    }

    pub fn encrypt(&self, plaintext: &[u8], salt: &[u8; SALT_LEN]) -> Result<Vec<u8>> {
        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce_bytes);

        let mut cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&*self.0));
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce_bytes), plaintext)
            .map_err(|e| anyhow!("Encrypt AES-GCM failed: {:?}", e))?;

        let mut blob = Vec::with_capacity(SALT_LEN + NONCE_LEN + ciphertext.iter().len());
        blob.extend_from_slice(salt);
        blob.extend_from_slice(&nonce_bytes);
        blob.extend_from_slice(&ciphertext);
        Ok(blob)
    }

    pub fn decrypt(&self, blob: &[u8]) -> Result<Vec<u8>> {
        anyhow::ensure!(blob.len() > SALT_LEN + NONCE_LEN, "Blob too short - corrupted file.");

        let nonce = Nonce::from_slice(&blob[SALT_LEN..SALT_LEN + NONCE_LEN]);
        let ciphertext = &blob[SALT_LEN + NONCE_LEN..];

        let mut cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&*self.0));

        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| anyhow!("Decrypt failed - incorrect PIN or corrupted data: {:?}", e))
    }

    fn derive(pin: &str, salt: &[u8]) -> Result<Self> {
        let params = Params::new(MEM_COST, TIME_COST, PARALLELISM, Some(KEY_LEN))
            .map_err(|e| anyhow!("Bad Argon2 settings value: {:?}", e))?;
        let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

        let mut key = Zeroizing::new([0u8; KEY_LEN]);
        argon2
            .hash_password_into(pin.as_bytes(), salt, &mut *key)
            .map_err(|e| anyhow!("Argon2 derive failed: {:?}", e))?;

        Ok(Self(key))
    }
}
