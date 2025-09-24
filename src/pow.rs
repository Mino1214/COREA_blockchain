use argon2::{Argon2, Params, Algorithm, Version};
use sha2::{Sha256, Digest};
use hex;

use crate::block::{Block, BlockHeader};
use crate::tx::Tx;
use crate::blockchain::merkle_root;

#[derive(Debug, Clone)]
pub struct PowParams {
    pub mem_cost_kib: u32,
    pub time_cost: u32,
    pub lanes: u32,
}

pub fn header_preimage(h: &BlockHeader) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&h.version.to_le_bytes());
    v.extend_from_slice(&h.index.to_le_bytes());
    v.extend_from_slice(h.prev_hash.as_bytes());
    v.extend_from_slice(h.merkle_root.as_bytes());
    v.extend_from_slice(&h.timestamp.to_le_bytes());
    v.extend_from_slice(&h.bits.to_le_bytes());
    v
}

fn pow_digest(preimage: &[u8], nonce: u64, params: &PowParams) -> [u8; 32] {
    let mut seed = Vec::with_capacity(preimage.len() + 8);
    seed.extend_from_slice(preimage);
    seed.extend_from_slice(&nonce.to_le_bytes());

    let p = Params::new(params.mem_cost_kib, params.time_cost, params.lanes, None).unwrap();
    let a2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, p);

    let mut aout = [0u8; 32];
    a2.hash_password_into(&seed, b"corea-cpu-pow", &mut aout).unwrap();

    let mut h = Sha256::new();
    h.update(preimage);
    h.update(&nonce.to_le_bytes());
    h.update(&aout);
    let f = h.finalize();

    let mut out = [0u8; 32];
    out.copy_from_slice(&f);
    out
}

pub fn meets_target(d: &[u8; 32], target_bits: u32) -> bool {
    let bytes = (target_bits / 8) as usize;
    let rem = (target_bits % 8) as u8;

    if !d.iter().take(bytes).all(|&b| b == 0) {
        return false;
    }
    if rem == 0 {
        return true;
    }
    let mask: u8 = 0xFF << (8 - rem);
    (d[bytes] & mask) == 0
}

pub fn mine(mut header: BlockHeader, txs: &[Tx], params: &PowParams) -> Block {
    let pre = header_preimage(&header);
    let target_bits = header.bits;
    let mut nonce: u64 = 0;

    loop {
        let d = pow_digest(&pre, nonce, params);
        if meets_target(&d, target_bits) {
            let h = hex::encode(d);
            header.nonce = nonce;
            header.mix_hash = h.clone();

            return Block {
                index: header.index,             // ✅ BlockHeader에서 가져옴
                timestamp: header.timestamp,     // ✅ BlockHeader에서 가져옴
                prev_hash: header.prev_hash.clone(),
                hash: h,
                txs: txs.to_vec(),
                header,                          // ✅ 전체 header 포함
            };
        }
        nonce = nonce.wrapping_add(1);
    }
}

pub fn verify(block: &Block, params: &PowParams) -> bool {
    let ids: Vec<String> = block.txs.iter().map(|t| t.id()).collect();
    if merkle_root(&ids) != block.header.merkle_root {
        return false;
    }
    let pre = header_preimage(&block.header);
    let d = pow_digest(&pre, block.header.nonce, params);
    if !meets_target(&d, block.header.bits) {
        return false;
    }
    hex::encode(d) == block.hash
}