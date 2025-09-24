use serde::{Serialize, Deserialize};
use chrono::Utc;
use sha2::{Digest, Sha256};
use crate::block::Block;
use crate::tx::Tx;
use std::cmp;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub block_reward: u64,
}

impl Blockchain {
    // ⚡ Phase 2: 개선된 난이도 조정 파라미터
    pub const TARGET_BLOCK_TIME: u64 = 600; // 10분 (600초)

    // LWMA 파라미터
    pub const DIFFICULTY_WINDOW: usize = 60; // 60블록 윈도우 (더 부드러운 조정)
    pub const DIFFICULTY_ADJUST_WINDOW: usize = 2; // 2블록마다 조정

    // 난이도 범위
    pub const MIN_BITS: u32 = 16;  // 최소 난이도
    pub const MAX_BITS: u32 = 40;  // 최대 난이도

    // 조정 제한 (블록당)
    pub const MAX_ADJUSTMENT_UP: f64 = 1.1;    // 최대 10% 증가
    pub const MAX_ADJUSTMENT_DOWN: f64 = 0.9;  // 최대 10% 감소

    // 타임스탬프 보호 (완화된 설정)
    pub const MAX_FUTURE_TIME: i64 = 300; // 5분 미래 허용 (2분→5분)
    pub const TIMESTAMP_WINDOW: usize = 11; // 중간값 계산용
    pub const MIN_BLOCK_TIME: u64 = 1; // 최소 1초 간격

    pub fn load_or_init(path: &str) -> Self {
        match crate::storage::load_chain(path) {
            Some(mut bc) => {
                if bc.chain.is_empty() {
                    let genesis = Block::new(0, "0".to_string(), vec![], Self::MIN_BITS);
                    bc.chain.push(genesis);
                    let _ = crate::storage::save_chain(path, &bc);
                } else {
                    println!("✅ Loaded blockchain (height: {})", bc.height());
                }
                bc
            }
            None => {
                let genesis = Block::new(0, "0".to_string(), vec![], Self::MIN_BITS);
                let bc = Blockchain { chain: vec![genesis], block_reward: 100 };
                let _ = crate::storage::save_chain(path, &bc);
                bc
            }
        }
    }

    pub fn new() -> Self {
        let genesis = Block::new(0, "0".to_string(), vec![], Self::MIN_BITS);
        Blockchain { chain: vec![genesis], block_reward: 100 }
    }

    /// 🎯 Phase 2: LWMA (Linear Weighted Moving Average) 난이도 조정
    /// Monero와 유사한 알고리즘 - 매우 안정적이고 반응성 좋음
    pub fn calculate_difficulty(&self) -> u32 {
        let chain_len = self.chain.len();

        if chain_len == 0 {
            return Self::MIN_BITS;
        }

        if chain_len <= Self::DIFFICULTY_ADJUST_WINDOW {
            return self.chain.last().unwrap().header.bits;
        }

        // 2블록마다만 조정
        if chain_len % Self::DIFFICULTY_ADJUST_WINDOW != 0 {
            return self.chain.last().unwrap().header.bits;
        }

        let window = cmp::min(Self::DIFFICULTY_WINDOW, chain_len - 1);

        let blocks: Vec<_> = self.chain.iter()
            .rev()
            .take(window + 1)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        // LWMA 계산
        let mut weighted_sum: f64 = 0.0;
        let mut time_sum: i64 = 0;
        let mut weight_sum: f64 = 0.0;
        let mut valid_blocks = 0;

        for i in 1..blocks.len() {
            let time_diff = blocks[i].timestamp as i64 - blocks[i-1].timestamp as i64;

            // 이상치 필터링 (0초 또는 음수 제외)
            if time_diff <= 0 {
                continue;
            }

            // 너무 긴 시간도 제한
            let solve_time = time_diff.min(Self::TARGET_BLOCK_TIME as i64 * 10);

            let weight = (valid_blocks + 1) as f64;
            let difficulty = 2_f64.powf(blocks[i].header.bits as f64);

            weighted_sum += difficulty * weight;
            time_sum += solve_time * (weight as i64);
            weight_sum += weight;
            valid_blocks += 1;
        }

        // 유효한 블록이 너무 적으면 현재 난이도 유지
        if valid_blocks < 5 || weight_sum == 0.0 || time_sum <= 0 {
            return self.chain.last().unwrap().header.bits;
        }

        let avg_difficulty = weighted_sum / weight_sum;
        let avg_time = time_sum as f64 / weight_sum;

        // 조정 비율 계산
        let adjustment_ratio = (Self::TARGET_BLOCK_TIME as f64 / avg_time)
            .clamp(Self::MAX_ADJUSTMENT_DOWN, Self::MAX_ADJUSTMENT_UP);

        let current_bits = self.chain.last().unwrap().header.bits;
        let new_difficulty = avg_difficulty * adjustment_ratio;
        let new_bits = (new_difficulty.log2()).round() as u32;

        new_bits.clamp(Self::MIN_BITS, Self::MAX_BITS)
    }

    /// 🔒 Phase 2: 타임스탬프 검증 (보안 강화)
    pub fn validate_timestamp(&self, block: &Block) -> bool {
        let now = Utc::now().timestamp() as u64;

        // 1. 미래 시간 체크
        if block.timestamp > now + Self::MAX_FUTURE_TIME as u64 {
            println!("❌ 블록 타임스탬프가 너무 미래임: {} > {}",
                     block.timestamp, now + Self::MAX_FUTURE_TIME as u64);
            return false;
        }

        // 2. 과거 시간 체크 (median time past)
        if self.chain.len() >= Self::TIMESTAMP_WINDOW {
            let median_time = self.get_median_time_past();
            if block.timestamp <= median_time {
                println!("❌ 블록 타임스탬프가 중간값보다 과거: {} <= {}",
                         block.timestamp, median_time);
                return false;
            }
        }

        true
    }

    /// 중간값 시간 계산 (과거 11개 블록)
    fn get_median_time_past(&self) -> u64 {
        let window_size = cmp::min(Self::TIMESTAMP_WINDOW, self.chain.len());

        if window_size == 0 {
            return 0;
        }

        let mut timestamps: Vec<u64> = self.chain.iter()
            .rev()
            .take(window_size)
            .map(|b| b.timestamp)
            .collect();

        timestamps.sort_unstable();

        // 중간값 계산 (짝수일 때는 낮은 값 선택)
        timestamps[timestamps.len() / 2]
    }

    /// 🛡️ Phase 2: 개선된 블록 검증
    pub fn add_validated_block(&mut self, block: Block, path: &str) -> bool {
        // 1. 기본 검증
        let expected_prev_hash = self.last_hash();
        if block.prev_hash != expected_prev_hash {
            println!("❌ 잘못된 이전 해시");
            return false;
        }

        let expected_index = self.chain.len() as u64;
        if block.index != expected_index {
            println!("❌ 잘못된 블록 인덱스");
            return false;
        }

        // 2. 타임스탬프 검증 (수정된 버전)
        if !self.validate_timestamp(&block) {
            // 동기화 중일 때는 경고만 표시
            if self.is_syncing() {
                println!("⚠️ 동기화 중 타임스탬프 경고 (무시)");
            } else {
                return false;
            }
        }

        // 3. 난이도 검증 (유연하게)
        let expected_bits = self.calculate_difficulty();
        let last_bits = self.chain.last().map(|b| b.header.bits).unwrap_or(expected_bits);

        // 2블록 조정 주기이므로 이전 난이도도 허용
        if block.header.bits != expected_bits && block.header.bits != last_bits {
            // 1 차이까지는 허용 (네트워크 지연 고려)
            let diff = (block.header.bits as i32 - expected_bits as i32).abs();
            if diff > 1 {
                println!("❌ 잘못된 난이도: {} (예상: {} ±1)",
                         block.header.bits, expected_bits);
                return false;
            }
        }

        // 4. 해시 검증
        if !block.is_valid() {
            println!("❌ 유효하지 않은 블록 해시");
            return false;
        }

        self.chain.push(block);
        let _ = crate::storage::save_chain(path, self);
        true
    }

    /// 동기화 상태 확인용 플래그
    pub fn is_syncing(&self) -> bool {
        // 마지막 블록이 1분 이상 오래됐으면 동기화 중으로 간주
        if let Some(last) = self.chain.last() {
            let now = Utc::now().timestamp() as u64;
            return (now - last.timestamp) > 60;
        }
        false
    }

    /// 체인 검증 (동기화용 - 더 관대함)
    pub fn validate_chain_for_sync(&self, chain: &Blockchain) -> bool {
        if chain.chain.is_empty() {
            return false;
        }

        let genesis = &chain.chain[0];
        if genesis.index != 0 || genesis.prev_hash != "0" {
            return false;
        }

        for i in 1..chain.chain.len() {
            let current = &chain.chain[i];
            let prev = &chain.chain[i - 1];

            // 인덱스 검증
            if current.index != prev.index + 1 {
                return false;
            }

            // 해시 체인 검증
            if current.prev_hash != prev.hash {
                return false;
            }

            // 타임스탬프는 순서만 체크 (같아도 OK)
            if current.timestamp < prev.timestamp {
                // 동기화 중에는 경고만
                println!("⚠️ 타임스탬프 역전 감지: 블록 {} ({} < {})",
                         current.index, current.timestamp, prev.timestamp);
            }

            // 블록 자체 검증
            if !current.is_valid() {
                return false;
            }
        }

        true
    }

    /// 📊 Phase 2: 네트워크 상태 모니터링
    pub fn get_network_stats(&self) -> NetworkStats {
        if self.chain.len() < 2 {
            return NetworkStats::default();
        }

        let window = cmp::min(100, self.chain.len() - 1);
        let recent_blocks: Vec<_> = self.chain.iter()
            .rev()
            .take(window + 1)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        let mut block_times = Vec::new();
        let mut total_difficulty: u128 = 0;

        for i in 1..recent_blocks.len() {
            let time_diff = recent_blocks[i].timestamp - recent_blocks[i-1].timestamp;
            block_times.push(time_diff);
            total_difficulty += 2_u128.pow(recent_blocks[i].header.bits);
        }

        // 통계 계산
        block_times.sort_unstable();
        let median_time = if !block_times.is_empty() {
            block_times[block_times.len() / 2]
        } else {
            Self::TARGET_BLOCK_TIME
        };

        let avg_time = if !block_times.is_empty() {
            block_times.iter().sum::<u64>() / block_times.len() as u64
        } else {
            Self::TARGET_BLOCK_TIME
        };

        let hashrate = if window > 0 {
            let total_time = recent_blocks.last().unwrap().timestamp
                - recent_blocks.first().unwrap().timestamp;
            if total_time > 0 {
                (total_difficulty / total_time as u128) as f64
            } else {
                0.0
            }
        } else {
            0.0
        };

        NetworkStats {
            current_difficulty: self.chain.last().map(|b| b.header.bits).unwrap_or(Self::MIN_BITS),
            average_block_time: avg_time,
            median_block_time: median_time,
            network_hashrate: hashrate,
            blocks_in_window: window,
        }
    }

    pub fn calculate_chainwork(&self) -> u128 {
        self.chain.iter()
            .map(|block| 2_u128.pow(block.header.bits))
            .sum()
    }

    pub fn is_stronger_than(&self, other: &Blockchain) -> bool {
        let my_work = self.calculate_chainwork();
        let other_work = other.calculate_chainwork();

        if my_work == other_work {
            return self.height() >= other.height();
        }

        my_work > other_work
    }

    pub fn replace_with_stronger_chain(&mut self, other: &Blockchain, path: &str) -> bool {
        // 동기화용 검증 사용
        if other.is_stronger_than(self) && self.validate_chain_for_sync(other) {
            println!("🔄 Chain replaced: height {} → {}", self.height(), other.height());
            self.chain = other.chain.clone();
            let _ = crate::storage::save_chain(path, self);
            return true;
        }
        false
    }

    pub fn validate_chain(&self, chain: &Blockchain) -> bool {
        if chain.chain.is_empty() {
            return false;
        }

        let genesis = &chain.chain[0];
        if genesis.index != 0 || genesis.prev_hash != "0" {
            return false;
        }

        // 각 블록 검증
        for i in 1..chain.chain.len() {
            let current = &chain.chain[i];
            let prev = &chain.chain[i - 1];

            // 인덱스 검증
            if current.index != prev.index + 1 {
                return false;
            }

            // 해시 체인 검증
            if current.prev_hash != prev.hash {
                return false;
            }

            // 타임스탬프 순서 검증
            if current.timestamp < prev.timestamp {
                return false;
            }

            // 블록 자체 검증
            if !current.is_valid() {
                return false;
            }
        }

        true
    }

    /// 🎲 개선된 난이도 정보 표시
    pub fn get_difficulty_info(&self) -> (u32, u64, f64) {
        let bits = if self.chain.is_empty() {
            Self::MIN_BITS
        } else {
            self.calculate_difficulty()
        };

        let target = 2_u64.pow(bits);

        // 네트워크 통계 기반 실제 예상 시간
        let stats = self.get_network_stats();
        let estimated_time = if stats.network_hashrate > 0.0 {
            target as f64 / stats.network_hashrate
        } else {
            // 기본 추정
            match bits {
                0..=12 => 0.1,
                13..=16 => 1.0,
                17..=20 => 10.0,
                21..=24 => 60.0,
                25..=28 => 600.0,
                29..=32 => 3600.0,
                33..=36 => 18000.0,
                _ => 86400.0,
            }
        };

        (bits, target, estimated_time)
    }

    pub fn add_block(&mut self, miner: &str) -> &Block {
        let index = self.chain.len() as u64;
        let prev_hash = self.chain.last()
            .map(|b| b.hash.clone())
            .unwrap_or("0".to_string());

        let reward_tx = Tx {
            from: "network".to_string(),
            to: miner.to_string(),
            amount: self.block_reward,
            note: "block reward".to_string(),
            timestamp: Utc::now().timestamp() as u64,
            signature: None,
        };

        let bits = self.calculate_difficulty();

        let block = Block::new(index, prev_hash, vec![reward_tx], bits);
        self.chain.push(block);
        self.chain.last().unwrap()
    }

    pub fn height(&self) -> usize {
        if self.chain.is_empty() { 0 } else { self.chain.len() - 1 }
    }

    pub fn last_hash(&self) -> String {
        self.chain.last()
            .map(|b| b.hash.clone())
            .unwrap_or("0".to_string())
    }

    pub fn balance_of(&self, address: &str) -> i64 {
        let mut balance: i64 = 0;
        for block in &self.chain {
            for tx in &block.txs {
                if tx.from == address {
                    balance -= tx.amount as i64;
                }
                if tx.to == address {
                    balance += tx.amount as i64;
                }
            }
        }
        balance
    }

    pub fn merkle_root_from_txs(txs: &[Tx]) -> String {
        if txs.is_empty() {
            return "0000000000000000000000000000000000000000000000000000000000000000".to_string();
        }

        let tx_hashes: Vec<String> = txs.iter().map(|tx| {
            let mut hasher = Sha256::new();
            hasher.update(format!("{:?}", tx));
            format!("{:x}", hasher.finalize())
        }).collect();

        merkle_root(&tx_hashes)
    }
}

/// 네트워크 통계 구조체
#[derive(Debug, Clone, Default)]
pub struct NetworkStats {
    pub current_difficulty: u32,
    pub average_block_time: u64,
    pub median_block_time: u64,
    pub network_hashrate: f64,
    pub blocks_in_window: usize,
}

impl NetworkStats {
    pub fn display(&self) {
        println!("📊 네트워크 상태:");
        println!("   현재 난이도: {} bits", self.current_difficulty);
        println!("   평균 블록 시간: {}초", self.average_block_time);
        println!("   중간값 블록 시간: {}초", self.median_block_time);
        println!("   네트워크 해시레이트: {:.2} H/s", self.network_hashrate);
        println!("   분석 블록 수: {}", self.blocks_in_window);
    }
}

pub fn merkle_root(ids: &[String]) -> String {
    if ids.is_empty() {
        return "0000000000000000000000000000000000000000000000000000000000000000".to_string();
    }

    let mut layer: Vec<[u8; 32]> = ids.iter().map(|s| leaf_hash(s)).collect();

    while layer.len() > 1 {
        if layer.len() % 2 == 1 {
            let last = *layer.last().unwrap();
            layer.push(last);
        }
        let mut next = Vec::with_capacity(layer.len() / 2);
        for i in (0..layer.len()).step_by(2) {
            let mut h = Sha256::new();
            h.update(&layer[i]);
            h.update(&layer[i + 1]);
            let out = h.finalize();
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&out);
            next.push(arr);
        }
        layer = next;
    }
    hex::encode(layer[0])
}

pub fn leaf_hash(id_hex: &str) -> [u8; 32] {
    let raw = hex::decode(id_hex).unwrap_or_else(|_| id_hex.as_bytes().to_vec());
    let mut h = Sha256::new();
    h.update(&raw);
    let out = h.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}