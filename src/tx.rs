use serde::{Serialize, Deserialize};
use chrono::Utc;
use ed25519_dalek::{Signature, PublicKey, Verifier};
use crate::wallet::Wallet;
use sha2::{Digest};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tx {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub note: String,
    pub timestamp: u64,
    pub signature: Option<String>, // HEX 인코딩된 서명
}

impl Tx {
    pub fn new(from: String, to: String, amount: u64, note: String) -> Self {
        Tx {
            from,
            to,
            amount,
            note,
            timestamp: Utc::now().timestamp() as u64,
            signature: None,
        }
    }

    fn payload(&self) -> Vec<u8> {
        format!("{}{}{}{}{}", self.from, self.to, self.amount, self.note, self.timestamp)
            .into_bytes()
    }

    pub fn sign(&mut self, wallet: &Wallet) {
        let sig = wallet.sign(&self.payload());
        self.signature = Some(hex::encode(sig.to_bytes()));
    }

    pub fn verify(&self, public: &PublicKey) -> bool {
        if let Some(sig_hex) = &self.signature {
            if let Ok(sig_bytes) = hex::decode(sig_hex) {
                if let Ok(sig) = Signature::from_bytes(&sig_bytes) {
                    return public.verify(&self.payload(), &sig).is_ok();
                }
            }
        }
        false
    }

    pub fn id(&self) -> String {
        let mut hasher = sha2::Sha256::new();
        hasher.update(format!("{:?}{:?}{}", self.from, self.to, self.timestamp));
        hex::encode(hasher.finalize())
    }
}