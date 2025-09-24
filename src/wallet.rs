use ed25519_dalek::{Keypair, PublicKey, SecretKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;

pub struct Wallet {
    pub public: String,
    pub secret: SecretKey,
}

impl Wallet {
    pub fn new() -> Self {
        let mut rng = OsRng;
        let keypair = Keypair::generate(&mut rng);
        Wallet {
            public: hex::encode(keypair.public.as_bytes()),
            secret: keypair.secret,
        }
    }

    pub fn address(&self) -> String {
        self.public.clone()
    }

    pub fn sign(&self, msg: &[u8]) -> Signature {
        let sk_bytes = self.secret.to_bytes(); // [u8; 32]
        let kp = Keypair::from_bytes(&[sk_bytes.as_ref(), self.public.as_bytes()].concat())
            .expect("Failed to reconstruct keypair");
        kp.sign(msg)
    }

    pub fn verify(&self, msg: &[u8], sig: &Signature) -> bool {
        if let Ok(bytes) = hex::decode(&self.public) {
            if let Ok(public) = PublicKey::from_bytes(&bytes) {
                return public.verify(msg, sig).is_ok();
            }
        }
        false
    }
}