use serde::{Serialize, Deserialize};
use chrono::Utc;
use sha2::{Sha256, Digest};
use sha3::{Sha3_256, Keccak256};
use blake2::{Blake2b512, Blake2s256};
use crate::blockchain::Blockchain;
use crate::tx::Tx;
use std::collections::HashMap;

// AES 라운드 함수 (CPU 내장 명령어 활용)
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: u64,
    pub prev_hash: String,
    pub hash: String,
    pub txs: Vec<Tx>,
    pub header: BlockHeader,
}

impl Block {
    pub fn new(index: u64, prev_hash: String, txs: Vec<Tx>, bits: u32) -> Self {
        let timestamp = Utc::now().timestamp() as u64;
        let merkle_root = Blockchain::merkle_root_from_txs(&txs);

        let header = BlockHeader {
            version: 1,
            index,
            prev_hash: prev_hash.clone(),
            merkle_root: merkle_root.clone(),
            timestamp,
            bits,
            nonce: 0,
            mix_hash: String::new(),
        };

        let hash = Self::calculate_hash(&header);

        Block {
            index,
            timestamp,
            prev_hash,
            hash,
            txs,
            header,
        }
    }

    /// 🔥 강화된 메모리 하드 해시 알고리즘 (CPU 최적화)
    pub fn calculate_hash(header: &BlockHeader) -> String {
        // 난이도에 따른 메모리 크기 결정
        let memory_size = Self::get_memory_size(header.bits);

        // 1. 초기 시드 생성 (다중 해시 조합)
        let seed = Self::create_seed(header);

        // 2. 메모리 하드 스크래치패드 생성
        let scratchpad = Self::generate_scratchpad(&seed, memory_size);

        // 3. 랜덤 메모리 접근 패턴으로 믹싱
        let mixed = Self::memory_hard_loop(&scratchpad, &seed, header.nonce);

        // 4. 최종 해시 생성
        Self::finalize_hash(&mixed, header)
    }

    /// 초기 시드 생성 (여러 해시 함수 조합)
    fn create_seed(header: &BlockHeader) -> Vec<u8> {
        let data = format!(
            "{}:{}:{}:{}:{}:{}:{}",
            header.version,
            header.index,
            header.prev_hash,
            header.merkle_root,
            header.timestamp,
            header.bits,
            header.nonce
        );

        // 다중 해시 함수로 엔트로피 증가
        let mut sha256 = Sha256::new();
        sha256.update(data.as_bytes());
        let hash1 = sha256.finalize();

        let mut sha3 = Sha3_256::new();
        sha3.update(&hash1);
        sha3.update(data.as_bytes());
        let hash2 = sha3.finalize();

        let mut blake = Blake2b512::new();
        blake.update(&hash2);
        blake.update(&hash1);
        let hash3 = blake.finalize();

        // 모든 해시 결합
        [hash1.as_slice(), hash2.as_slice(), hash3.as_slice()].concat()
    }

    /// 메모리 스크래치패드 생성 (캐시 미스 유도)
    fn generate_scratchpad(seed: &[u8], size_mb: usize) -> Vec<u64> {
        let size = (size_mb * 1024 * 1024) / 8; // MB to u64 elements
        let mut scratchpad = Vec::with_capacity(size);

        // Keccak 기반 의사 랜덤 생성
        let mut keccak = Keccak256::new();
        keccak.update(seed);

        let mut state = keccak.finalize_reset().to_vec();

        for i in 0..size {
            // 주기적으로 상태 업데이트
            if i % 1024 == 0 {
                keccak.update(&state);
                keccak.update(&(i as u64).to_le_bytes());
                state = keccak.finalize_reset().to_vec();
            }

            // XOR과 회전으로 의사 랜덤값 생성
            let value = u64::from_le_bytes([
                state[i % 32],
                state[(i + 1) % 32],
                state[(i + 2) % 32],
                state[(i + 3) % 32],
                state[(i + 4) % 32],
                state[(i + 5) % 32],
                state[(i + 6) % 32],
                state[(i + 7) % 32],
            ]);

            scratchpad.push(value.rotate_left((i % 64) as u32) ^ (i as u64));
        }

        scratchpad
    }

    /// 메모리 하드 루프 (랜덤 접근 패턴)
    fn memory_hard_loop(scratchpad: &[u64], seed: &[u8], nonce: u64) -> Vec<u8> {
        let mut state = [0u64; 8];

        // 초기 상태 설정
        for (i, chunk) in seed.chunks(8).enumerate().take(8) {
            let arr: [u8; 8] = chunk.try_into().unwrap_or_default();
            state[i] = u64::from_le_bytes(arr);
        }
        state[0] ^= nonce;

        let scratchpad_len = scratchpad.len();
        let iterations = 2048; // 메모리 접근 횟수

        // 의사 랜덤 메모리 접근
        for i in 0..iterations {
            // 현재 상태로 다음 인덱스 결정
            let index1 = (state[0] ^ state[4]) as usize % scratchpad_len;
            let index2 = (state[1] ^ state[5]) as usize % scratchpad_len;
            let index3 = (state[2] ^ state[6]) as usize % scratchpad_len;
            let index4 = (state[3] ^ state[7]) as usize % scratchpad_len;

            // 메모리에서 값 읽기 (캐시 미스 유도)
            let mem1 = scratchpad[index1];
            let mem2 = scratchpad[index2];
            let mem3 = scratchpad[index3];
            let mem4 = scratchpad[index4];

            // AES 유사 라운드 함수 (CPU 최적화)
            state[0] = Self::aes_round(state[0], mem1);
            state[1] = Self::aes_round(state[1], mem2);
            state[2] = Self::aes_round(state[2], mem3);
            state[3] = Self::aes_round(state[3], mem4);

            // 상태 믹싱
            state[4] = state[4].wrapping_add(mem1).rotate_left(17);
            state[5] = state[5].wrapping_add(mem2).rotate_left(21);
            state[6] = state[6].wrapping_add(mem3).rotate_left(13);
            state[7] = state[7].wrapping_add(mem4).rotate_left(29);

            // 상태 섞기
            if i % 16 == 0 {
                Self::mix_state(&mut state);
            }
        }

        // 최종 상태를 바이트로 변환
        state.iter()
            .flat_map(|&x| x.to_le_bytes())
            .collect()
    }

    /// AES 라운드 함수 시뮬레이션 (CPU 친화적)
    #[inline(always)]
    fn aes_round(state: u64, key: u64) -> u64 {
        // S-Box 대체 (간단한 비선형 변환)
        let mut result = state ^ key;
        result = result.wrapping_mul(0x9e3779b97f4a7c15); // 황금비
        result = result.rotate_left(23);
        result ^= result >> 17;
        result = result.wrapping_mul(0xbf58476d1ce4e5b9);
        result ^= result >> 31;
        result
    }

    /// 상태 믹싱 함수
    fn mix_state(state: &mut [u64; 8]) {
        // ChaCha20 유사 쿼터 라운드
        let a = state[0];
        let b = state[1];
        let c = state[2];
        let d = state[3];

        state[0] = a.wrapping_add(b).rotate_left(16);
        state[3] = (d ^ state[0]).rotate_left(12);
        state[2] = c.wrapping_add(state[3]).rotate_left(8);
        state[1] = (b ^ state[2]).rotate_left(7);

        // 하위 4개 원소도 믹싱
        let e = state[4];
        let f = state[5];
        let g = state[6];
        let h = state[7];

        state[4] = e.wrapping_add(f).rotate_left(16);
        state[7] = (h ^ state[4]).rotate_left(12);
        state[6] = g.wrapping_add(state[7]).rotate_left(8);
        state[5] = (f ^ state[6]).rotate_left(7);
    }

    /// 최종 해시 생성
    fn finalize_hash(mixed: &[u8], header: &BlockHeader) -> String {
        // 다중 해시로 최종 처리
        let mut blake = Blake2s256::new();
        blake.update(mixed);
        blake.update(&header.nonce.to_le_bytes());
        let hash1 = blake.finalize();

        let mut sha3 = Sha3_256::new();
        sha3.update(&hash1);
        sha3.update(mixed);
        let hash2 = sha3.finalize();

        let mut sha256 = Sha256::new();
        sha256.update(&hash2);
        sha256.update(&hash1);
        let final_hash = sha256.finalize();

        hex::encode(final_hash)
    }

    /// 난이도에 따른 메모리 크기 결정
    fn get_memory_size(bits: u32) -> usize {
        match bits {
            0..=16 => 1,      // 1MB
            17..=20 => 2,     // 2MB
            21..=24 => 4,     // 4MB
            25..=28 => 8,     // 8MB
            29..=32 => 16,    // 16MB
            33..=36 => 32,    // 32MB
            _ => 64,          // 64MB
        }
    }

    /// 블록 유효성 검증
    pub fn is_valid(&self) -> bool {
        let calculated = Self::calculate_hash(&self.header);
        calculated == self.hash
    }

    /// 채굴 완료 후 블록 업데이트
    pub fn finalize_with_nonce(mut self, nonce: u64) -> Self {
        self.header.nonce = nonce;
        self.hash = Self::calculate_hash(&self.header);
        self
    }

    /// 빠른 검증용 라이트 해시 (옵션)
    pub fn calculate_light_hash(header: &BlockHeader) -> String {
        // 검증 전용 경량 버전 (메모리 사용 최소화)
        let data = format!(
            "{}:{}:{}:{}:{}:{}:{}",
            header.version,
            header.index,
            header.prev_hash,
            header.merkle_root,
            header.timestamp,
            header.bits,
            header.nonce
        );

        let mut blake = Blake2s256::new();
        blake.update(data.as_bytes());

        for _ in 0..100 { // 가벼운 반복
            let temp = blake.finalize_reset();
            blake.update(&temp);
            blake.update(&header.nonce.to_le_bytes());
        }

        hex::encode(blake.finalize())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub version: u32,
    pub index: u64,
    pub prev_hash: String,
    pub merkle_root: String,
    pub timestamp: u64,
    pub bits: u32,
    pub nonce: u64,
    pub mix_hash: String,
}

// Cargo.toml에 추가할 의존성:
// [dependencies]
// sha2 = "0.10"
// sha3 = "0.10"
// blake2 = "0.10"
// hex = "0.4"