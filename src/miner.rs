use std::time::{Duration, Instant};
use hex;
use chrono::{Utc};
use crate::block::{Block};
use crate::tx::Tx;
use crate::blockchain::Blockchain;
use std::fs::OpenOptions;
use std::io::Write;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub enum NodeMode {
    Full,
    Pruned { keep: usize },
    Light,
}

#[derive(Debug, Clone)]
pub struct MinerState {
    pub address: String,
    pub target_bits: u32,
    pub mined_blocks: u64,
    pub logs: Vec<String>,
    pub tries: u64,
    pub solved: u64,
    pub last_hash: String,
    pub start: Instant,
    pub mode: NodeMode,
    pub chain: Blockchain,
    pub is_mining: bool,
    pub cpu_hashrate: Option<u64>, // CPU 해시레이트 저장
}

impl MinerState {
    pub fn new(address: String, target_bits: u32, mode: NodeMode) -> Self {
        MinerState {
            address,
            target_bits,
            mined_blocks: 0,
            logs: Vec::new(),
            tries: 0,
            solved: 0,
            last_hash: String::new(),
            start: Instant::now(),
            mode,
            chain: Blockchain::new(),
            is_mining: false,
            cpu_hashrate: None,
        }
    }

    /// CPU 성능 벤치마킹 및 적절한 난이도 설정
    pub fn calibrate_difficulty(&mut self, target_minutes: u64) {
        println!("🔬 CPU 성능 벤치마킹 중... (5초 소요)");

        // 5초간 벤치마킹
        let hashrate = benchmark_hashrate(5);
        self.cpu_hashrate = Some(hashrate);

        println!("⚡ CPU 해시레이트: {} H/s", hashrate);

        // 목표 시간(분)을 초로 변환
        let target_seconds = target_minutes * 60;

        // 적절한 난이도 계산
        let optimal_bits = choose_initial_bits(
            hashrate,
            target_seconds,
            Blockchain::MIN_BITS,
            Blockchain::MAX_BITS
        );

        self.target_bits = optimal_bits;

        let estimated_tries = 2_u64.pow(optimal_bits);
        let estimated_time = estimated_tries as f64 / hashrate as f64;

        println!("🎯 최적 난이도: {} (예상 시간: {:.1}분)",
                 optimal_bits, estimated_time / 60.0);
    }

    /// 동적 난이도 조정 (채굴 성과 기반)
    pub fn adjust_difficulty_based_on_performance(&mut self, target_minutes: u64) {
        if self.solved == 0 {
            return; // 아직 블록을 풀지 못했으면 조정 안함
        }

        if let Some(hashrate) = self.cpu_hashrate {
            let runtime_seconds = self.start.elapsed().as_secs();
            let actual_time_per_block = runtime_seconds as f64 / self.solved as f64;
            let target_time_per_block = (target_minutes * 60) as f64;

            // 실제 시간이 목표의 50% 미만이면 난이도 증가
            if actual_time_per_block < target_time_per_block * 0.5 {
                if self.target_bits < Blockchain::MAX_BITS {
                    self.target_bits += 1;
                    println!("⬆️ 난이도 증가: {} (너무 빨라서)", self.target_bits);
                }
            }
            // 실제 시간이 목표의 200% 초과면 난이도 감소
            else if actual_time_per_block > target_time_per_block * 2.0 {
                if self.target_bits > Blockchain::MIN_BITS {
                    self.target_bits -= 1;
                    println!("⬇️ 난이도 감소: {} (너무 느려서)", self.target_bits);
                }
            }
        }
    }

    pub fn add_log(&mut self, _msg: &str) {
        // 로그 기능 비활성화
    }

    pub fn chain_height(&self) -> usize {
        self.chain.height()
    }

    pub fn balance(&self) -> i64 {
        self.chain.balance_of(&self.address)
    }

    pub fn addr(&self) -> &str {
        &self.address
    }

    pub fn last_block_hash(&self) -> String {
        self.chain.last_hash()
    }

    pub fn is_mining(&self) -> bool {
        self.is_mining
    }

    pub fn get_current_difficulty(&self) -> Option<u32> {
        Some(self.target_bits)
    }

    pub fn start_mining(&mut self) {
        self.is_mining = true;
    }

    pub fn stop_mining(&mut self) {
        self.is_mining = false;
    }

    /// 개선된 채굴 함수 - 더 긴 타임아웃
    pub fn mine(
        &mut self,
        epoch: u64,
        prev_hash: &str,
        index: u64,
        reward: u64,
    ) -> Option<Block> {
        self.start_mining();

        let reward_tx = Tx {
            from: "network".to_string(),
            to: self.address.clone(),
            amount: reward,
            note: format!("Block reward at epoch {epoch}"),
            timestamp: Utc::now().timestamp() as u64,
            signature: None,
        };

        let txs = vec![reward_tx];

        // ✅ 체인 난이도 직접 가져오기
        let bits = self.chain.calculate_difficulty();

        let candidate_block = Block::new(index, prev_hash.to_string(), txs, bits);

        let mut nonce: u64 = 0;
        let max_tries = if let Some(hashrate) = self.cpu_hashrate {
            hashrate * 15 * 60
        } else {
            10_000_000
        };

        loop {
            if !self.is_mining {
                return None;
            }

            self.tries += 1;

            let mut temp_header = candidate_block.header.clone();
            temp_header.nonce = nonce;

            let hash = Block::calculate_hash(&temp_header);
            self.last_hash = hash.clone();

            if let Ok(hash_bytes) = hex::decode(&hash) {
                if meets_target(&hash_bytes, bits) {
                    self.mined_blocks += 1;
                    self.solved += 1;

                    let final_block = candidate_block.finalize_with_nonce(nonce);

                    self.stop_mining();
                    return Some(final_block);
                }
            }

            nonce = nonce.wrapping_add(1);

            if nonce > max_tries {
                self.stop_mining();
                return None;
            }
        }
    }
}

pub fn meets_target(digest: &[u8], bits: u32) -> bool {
    let leading_zeros = count_leading_zero_bits(digest);
    leading_zeros >= bits
}

fn count_leading_zero_bits(bytes: &[u8]) -> u32 {
    let mut count = 0;
    for &byte in bytes {
        if byte == 0 {
            count += 8;
        } else {
            count += byte.leading_zeros();
            break;
        }
    }
    count
}

/// CPU 해시레이트 벤치마킹
pub fn benchmark_hashrate(seconds: u64) -> u64 {
    let seconds = seconds.max(1);
    let deadline = Instant::now() + Duration::from_secs(seconds);

    let mut nonce: u64 = 0;
    let mut count: u64 = 0;

    while Instant::now() < deadline {
        let mut h = Sha256::new();
        h.update(&nonce.to_le_bytes());
        let _ = h.finalize();
        nonce = nonce.wrapping_add(1);
        count = count.wrapping_add(1);
    }

    count / seconds
}

/// 목표 시간에 맞는 최적 난이도 계산
pub fn choose_initial_bits(hps: u64, target_secs: u64, min_bits: u32, max_bits: u32) -> u32 {
    // 목표 시도 횟수 = 해시레이트 * 목표시간
    let expected_tries = (hps as f64) * (target_secs as f64);

    // 2^bits ≈ expected_tries 되도록 bits 계산
    let mut bits = expected_tries.max(1.0).log2().floor() as u32;

    // 약간의 여유를 두어 목표보다 살짝 더 어렵게 (과속 방지)
    bits = bits.saturating_add(1);

    // 범위 제한
    bits = bits.clamp(min_bits, max_bits);

    bits
}

/// 채굴 시작 시 호출할 초기화 함수
pub fn initialize_miner_with_benchmark(address: String, mode: NodeMode, target_minutes: u64) -> MinerState {
    let mut miner = MinerState::new(address, Blockchain::MIN_BITS, mode);

    // CPU 벤치마킹 및 난이도 보정
    miner.calibrate_difficulty(target_minutes);

    miner
}