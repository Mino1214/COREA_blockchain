use serde::{Serialize, Deserialize};
use chrono::Utc;
use sha2::{Digest, Sha256};
use crate::block::Block;
use crate::tx::Tx;
use std::cmp;
use std::collections::HashMap;

// 네트워크 설정 구조체 추가
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub network_name: String,
    pub chain_id: u64,
    pub network_magic: u32,
    pub genesis_config: GenesisConfig,
    pub consensus_params: ConsensusParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenesisConfig {
    pub timestamp: u64,
    pub genesis_message: String,
    pub initial_supply: u64,
    pub initial_allocations: HashMap<String, u64>,
    pub genesis_ceremony_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusParams {
    pub target_block_time: u64,
    pub difficulty_adjustment_interval: u64,
    pub max_block_size: usize,
    pub min_difficulty: u32,
    pub max_difficulty: u32,
    pub block_reward: u64,
    pub halving_interval: u64,
}

// 기존 Blockchain 구조체 유지 (호환성)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub block_reward: u64,
    pub checkpoint_manager: CheckpointManager,
    pub security_config: SecurityConfig,

    // 새로운 필드들 (Option으로 기존 호환성 유지)
    pub network_config: Option<NetworkConfig>,
    pub network_checkpoint_manager: Option<NetworkCheckpointManager>,
}

// 기존 CheckpointManager 구조체 유지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointManager {
    pub checkpoints: HashMap<u64, String>,
    pub auto_checkpoint_interval: u64,
    pub min_confirmations: usize,
    pub pending_checkpoints: Vec<PendingCheckpoint>,
}

// 새로운 NetworkCheckpointManager 구조체
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkCheckpointManager {
    pub finalized_checkpoints: HashMap<u64, NetworkCheckpoint>,
    pub pending_proposals: HashMap<u64, CheckpointProposal>,
    pub peer_votes: HashMap<u64, Vec<PeerVote>>,
    pub checkpoint_interval: u64,
    pub required_peer_agreement: f64,
    pub proposal_timeout: u64,
    pub min_participating_peers: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkCheckpoint {
    pub height: u64,
    pub hash: String,
    pub peer_confirmations: Vec<PeerConfirmation>,
    pub finalized_at: u64,
    pub total_chainwork: u128,
    pub confirmation_threshold_met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointProposal {
    pub height: u64,
    pub hash: String,
    pub proposer_peer_id: String,
    pub chainwork_evidence: u128,
    pub proposed_at: u64,
    pub supporting_peers: Vec<String>,
    pub block_confirmations: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerVote {
    pub peer_id: String,
    pub height: u64,
    pub hash: String,
    pub chainwork: u128,
    pub timestamp: u64,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerConfirmation {
    pub peer_id: String,
    pub confirmed_at: u64,
    pub chain_state_hash: String,
    pub block_count_confirmation: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingCheckpoint {
    pub height: u64,
    pub hash: String,
    pub confirmations: usize,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub max_reorg_depth: usize,
    pub timestamp_tolerance: u64,
    pub difficulty_change_limit: u32,
    pub min_peer_agreement: f64,
    pub enable_quantum_resistance: bool,
    pub max_future_time: u64,
    pub min_block_interval: u64,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        SecurityConfig {
            max_reorg_depth: 100,
            timestamp_tolerance: 120, // 2분
            difficulty_change_limit: 1,
            min_peer_agreement: 0.67, // 67% 합의
            enable_quantum_resistance: false,
            max_future_time: 120,
            min_block_interval: 1,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct NetworkStats {
    pub current_difficulty: u32,
    pub average_block_time: u64,
    pub median_block_time: u64,
    pub network_hashrate: f64,
    pub blocks_in_window: usize,
    pub chain_work: u128,
    pub security_score: f64,
}

impl NetworkStats {
    pub fn display(&self) {
        println!("📊 네트워크 상태:");
        println!("   현재 난이도: {} bits", self.current_difficulty);
        println!("   평균 블록 시간: {}초", self.average_block_time);
        println!("   중간값 블록 시간: {}초", self.median_block_time);
        println!("   네트워크 해시레이트: {:.2} H/s", self.network_hashrate);
        println!("   체인워크: {}", self.chain_work);
        println!("   보안 점수: {:.2}/10", self.security_score);
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointStats {
    pub total_checkpoints: usize,
    pub pending_proposals: usize,
    pub active_votes: usize,
    pub latest_checkpoint_height: u64,
    pub average_confirmation_time: u64,
}

// NetworkConfig 구현
impl NetworkConfig {
    // 메인넷 설정 - 완전한 Fair Launch
    pub fn mainnet() -> Self {
        NetworkConfig {
            network_name: "Corea Mainnet".to_string(),
            chain_id: 1,
            network_magic: 0x00000456,
            genesis_config: GenesisConfig {
                timestamp: 1704067200, // 2024-01-01 00:00:00 UTC
                genesis_message: "유구한 역사와 전통에 빛나는 우리 대한국민 - Corea Mainnet Genesis. Fair launch, no premine, 45.6B supply.".to_string(),
                initial_supply: 45_600_000_000 * 100_000_000, // 456억 COREA (소수점 8자리)
                initial_allocations: HashMap::new(),
                genesis_ceremony_hash: Some("corea_genesis_456".to_string()),
            },
            consensus_params: ConsensusParams {
                // target_block_time: 600,                // 10분
                target_block_time: 60,
                difficulty_adjustment_interval: 2016,  // 2주마다 난이도 조정
                max_block_size: 2 * 1024 * 1024,       // 2MB
                min_difficulty: 8,
                max_difficulty: 20,
                // min_difficulty: 16,
                // max_difficulty: 40,

                block_reward: 1000 * 100_000_000,      // 1000 COREA
                halving_interval: 400_000,             // 약 7.6년마다 반감 → 2100년 소멸
            },
        }
    }



    pub fn testnet() -> Self {
        NetworkConfig {
            network_name: "Corea Testnet".to_string(),
            chain_id: 2,
            network_magic: 0x10041004,
            genesis_config: GenesisConfig {
                timestamp: 1704067200 + 3600,
                genesis_message: "Corea testnet genesis - Testing ground for miners and developers".to_string(),
                initial_supply: 21_000_000 * 100_000_000,
                initial_allocations: {
                    let mut allocations = HashMap::new();
                    allocations.insert("faucet_testnet".to_string(), 100_000_000 * 100_000_000);
                    allocations
                },
                genesis_ceremony_hash: None,
            },
            consensus_params: ConsensusParams {
                target_block_time: 60, // 1분
                difficulty_adjustment_interval: 144,
                max_block_size: 2 * 1024 * 1024, // 2MB
                min_difficulty: 12,
                max_difficulty: 32,
                block_reward: 50 * 100_000_000,
                halving_interval: 10_000,
            },
        }
    }

    pub fn localnet() -> Self {
        NetworkConfig {
            network_name: "Corea Local".to_string(),
            chain_id: 1337,
            network_magic: 0x00001004,
            genesis_config: GenesisConfig {
                timestamp: Utc::now().timestamp() as u64,
                genesis_message: format!("Local development genesis - {}", Utc::now().format("%Y-%m-%d")),
                initial_supply: 1004 * 100_000_000,
                initial_allocations: {
                    let mut allocations = HashMap::new();
                    allocations.insert("local_dev_1".to_string(), 100 * 100_000_000);
                    allocations.insert("local_dev_2".to_string(), 100 * 100_000_000);
                    allocations.insert("local_faucet".to_string(), 500 * 100_000_000);
                    allocations
                },
                genesis_ceremony_hash: None,
            },
            consensus_params: ConsensusParams {
                target_block_time: 5,
                difficulty_adjustment_interval: 10,
                max_block_size: 10 * 1024 * 1024,
                min_difficulty: 8,
                max_difficulty: 20,
                block_reward: 10 * 100_000_000,
                halving_interval: 100,
            },
        }
    }

    pub fn calculate_block_reward(&self, block_height: u64) -> u64 {
        let halvings = block_height / self.consensus_params.halving_interval;

        if halvings >= 32 {
            return 0;
        }

        self.consensus_params.block_reward >> halvings
    }

    pub fn create_genesis_block(&self) -> Block {
        let mut genesis_txs = Vec::new();

        // 사전 할당 트랜잭션들
        for (address, amount) in &self.genesis_config.initial_allocations {
            genesis_txs.push(Tx {
                from: "genesis".to_string(),
                to: address.clone(),
                amount: *amount,
                note: format!("{} initial allocation", self.network_name),
                timestamp: self.genesis_config.timestamp,
                signature: None,
            });
        }

        // 제네시스 메시지 트랜잭션
        genesis_txs.push(Tx {
            from: "genesis".to_string(),
            to: "genesis".to_string(),
            amount: 0,
            note: self.genesis_config.genesis_message.clone(),
            timestamp: self.genesis_config.timestamp,
            signature: None,
        });

        let mut genesis_block = Block::new(
            0,
            "0".to_string(),
            genesis_txs,
            self.consensus_params.min_difficulty
        );

        genesis_block.timestamp = self.genesis_config.timestamp;
        genesis_block.hash = Self::calculate_network_genesis_hash(&genesis_block, &self);

        genesis_block
    }

    fn calculate_network_genesis_hash(block: &Block, config: &NetworkConfig) -> String {
        let mut hasher = Sha256::new();

        // 블록 기본 데이터
        hasher.update(&block.index.to_le_bytes());
        hasher.update(&block.timestamp.to_le_bytes());
        hasher.update(block.prev_hash.as_bytes());

        // 네트워크 고유 정보
        hasher.update(&config.chain_id.to_le_bytes());
        hasher.update(&config.network_magic.to_le_bytes());
        hasher.update(config.network_name.as_bytes());
        hasher.update(config.genesis_config.genesis_message.as_bytes());

        // 합의 파라미터
        hasher.update(&config.consensus_params.target_block_time.to_le_bytes());
        hasher.update(&config.consensus_params.block_reward.to_le_bytes());
        hasher.update(&config.consensus_params.halving_interval.to_le_bytes());

        hex::encode(hasher.finalize())
    }

    pub fn print_network_info(&self) {
        println!("네트워크 정보:");
        println!("==========================================");
        println!("이름: {}", self.network_name);
        println!("체인 ID: {}", self.chain_id);
        println!("매직 넘버: 0x{:08X}", self.network_magic);
        println!("제네시스 타임스탬프: {}", self.genesis_config.timestamp);
        println!("목표 블록 시간: {}초", self.consensus_params.target_block_time);
        println!("초기 블록 보상: {:.8} COREA", self.consensus_params.block_reward as f64 / 100_000_000.0);
        println!("반감기 간격: {} 블록", self.consensus_params.halving_interval);
        println!("최대 공급량: {:.8} COREA", self.genesis_config.initial_supply as f64 / 100_000_000.0);
        println!("사전 할당: {} 개 주소", self.genesis_config.initial_allocations.len());
        println!("제네시스 메시지: {}", self.genesis_config.genesis_message);
        println!("==========================================");
    }
}

// NetworkCheckpointManager 구현
impl NetworkCheckpointManager {
    pub fn new() -> Self {
        NetworkCheckpointManager {
            finalized_checkpoints: HashMap::new(),
            pending_proposals: HashMap::new(),
            peer_votes: HashMap::new(),
            checkpoint_interval: 1000,
            required_peer_agreement: 0.67,
            proposal_timeout: 3600,
            min_participating_peers: 3,
        }
    }

    pub fn propose_checkpoint(
        &mut self,
        height: u64,
        hash: String,
        proposer_id: String,
        chainwork: u128
    ) -> Result<(), String> {
        if height % self.checkpoint_interval != 0 {
            return Err("Invalid checkpoint height".to_string());
        }

        if self.pending_proposals.contains_key(&height) {
            return Err("Checkpoint proposal already exists for this height".to_string());
        }

        let proposal = CheckpointProposal {
            height,
            hash: hash.clone(),
            proposer_peer_id: proposer_id,
            chainwork_evidence: chainwork,
            proposed_at: Utc::now().timestamp() as u64,
            supporting_peers: Vec::new(),
            block_confirmations: 0,
        };

        self.pending_proposals.insert(height, proposal);
        self.peer_votes.insert(height, Vec::new());

        println!("Checkpoint proposed for height {}: {}", height, &hash[..16]);
        Ok(())
    }

    pub fn receive_peer_vote(&mut self, vote: PeerVote) -> Result<(), String> {
        if !self.pending_proposals.contains_key(&vote.height) {
            return Err("No proposal exists for this height".to_string());
        }

        if let Some(votes) = self.peer_votes.get(&vote.height) {
            if votes.iter().any(|v| v.peer_id == vote.peer_id) {
                return Err("Peer already voted for this checkpoint".to_string());
            }
        }

        let height = vote.height; // ✅ height 먼저 저장
        self.peer_votes.entry(height)
            .or_insert_with(Vec::new)
            .push(vote);

        self.check_consensus_reached(height)?;
        Ok(())
    }

    fn check_consensus_reached(&mut self, height: u64) -> Result<(), String> {
        // votes를 참조 대신 복사/클론
        let votes = self.peer_votes.get(&height).unwrap().clone();

        if votes.len() < self.min_participating_peers {
            return Ok(());
        }

        let hash_votes: HashMap<String, Vec<&PeerVote>> = votes.iter()
            .fold(HashMap::new(), |mut acc, vote| {
                acc.entry(vote.hash.clone()).or_insert_with(Vec::new).push(vote);
                acc
            });

        let required_votes = (votes.len() as f64 * self.required_peer_agreement).ceil() as usize;

        for (hash, supporting_votes) in hash_votes {
            if supporting_votes.len() >= required_votes {
                self.finalize_checkpoint(height, hash, supporting_votes)?;
                return Ok(());
            }
        }

        Ok(())
    }

    fn finalize_checkpoint(
        &mut self,
        height: u64,
        hash: String,
        supporting_votes: Vec<&PeerVote>
    ) -> Result<(), String> {
        let confirmations: Vec<PeerConfirmation> = supporting_votes.iter()
            .map(|vote| PeerConfirmation {
                peer_id: vote.peer_id.clone(),
                confirmed_at: vote.timestamp,
                chain_state_hash: vote.hash.clone(),
                block_count_confirmation: height,
            })
            .collect();

        let total_chainwork = supporting_votes.iter()
            .map(|vote| vote.chainwork)
            .max()
            .unwrap_or(0);

        let checkpoint = NetworkCheckpoint {
            height,
            hash: hash.clone(),
            peer_confirmations: confirmations,
            finalized_at: Utc::now().timestamp() as u64,
            total_chainwork,
            confirmation_threshold_met: true,
        };

        self.finalized_checkpoints.insert(height, checkpoint);
        self.pending_proposals.remove(&height);
        self.peer_votes.remove(&height);

        println!("Checkpoint finalized: height {}, hash {}", height, &hash[..16]);
        Ok(())
    }

    pub fn validate_checkpoint(&self, height: u64, hash: &str) -> bool {
        if let Some(checkpoint) = self.finalized_checkpoints.get(&height) {
            return checkpoint.hash == hash && checkpoint.confirmation_threshold_met;
        }
        false
    }

    pub fn cleanup_expired_proposals(&mut self) {
        let now = Utc::now().timestamp() as u64;

        self.pending_proposals.retain(|height, proposal| {
            let is_valid = now - proposal.proposed_at < self.proposal_timeout;
            if !is_valid {
                self.peer_votes.remove(height);
                println!("Expired checkpoint proposal removed: height {}", height);
            }
            is_valid
        });
    }

    pub fn should_propose_checkpoint(&self, height: u64) -> bool {
        height % self.checkpoint_interval == 0 &&
            !self.finalized_checkpoints.contains_key(&height) &&
            !self.pending_proposals.contains_key(&height)
    }

    pub fn detect_long_range_attack(&self, fork_point: u64, chain_length: u64) -> bool {
        let latest_checkpoint_height = self.finalized_checkpoints.keys()
            .max()
            .copied()
            .unwrap_or(0);

        if fork_point < latest_checkpoint_height {
            let reorg_depth = chain_length - fork_point;
            println!("Potential long-range attack detected: fork at {}, reorg depth: {}",
                     fork_point, reorg_depth);
            return true;
        }

        false
    }
}

// 기존 CheckpointManager 구현 유지
impl CheckpointManager {
    pub fn new() -> Self {
        let mut checkpoints = HashMap::new();
        checkpoints.insert(0, "0000000000000000000000000000000000000000000000000000000000000000".to_string());

        CheckpointManager {
            checkpoints,
            auto_checkpoint_interval: 1000,
            min_confirmations: 100,
            pending_checkpoints: Vec::new(),
        }
    }

    pub fn add_hardcoded_checkpoint(&mut self, height: u64, hash: String) {
        self.checkpoints.insert(height, hash);
        println!("✅ 하드코딩 체크포인트 추가: height {}", height);
    }

    pub fn validate_checkpoint(&self, height: u64, hash: &str) -> bool {
        if let Some(expected_hash) = self.checkpoints.get(&height) {
            if hash != expected_hash {
                println!("❌ 체크포인트 불일치: height {} - expected {}, got {}",
                         height, expected_hash, hash);
                return false;
            }
        }
        true
    }

    pub fn should_create_checkpoint(&self, height: u64) -> bool {
        height > 0 && height % self.auto_checkpoint_interval == 0
    }

    pub fn add_pending_checkpoint(&mut self, height: u64, hash: String) {
        let checkpoint = PendingCheckpoint {
            height,
            hash: hash.clone(),
            confirmations: 1,
            timestamp: Utc::now().timestamp() as u64,
        };

        if let Some(existing) = self.pending_checkpoints.iter_mut().find(|cp| cp.height == height) {
            if existing.hash == hash {
                existing.confirmations += 1;
            }
        } else {
            self.pending_checkpoints.push(checkpoint);
        }

        let now = Utc::now().timestamp() as u64;
        self.pending_checkpoints.retain(|cp| now - cp.timestamp < 86400);
    }

    pub fn process_pending_checkpoints(&mut self) {
        let mut new_checkpoints = Vec::new();

        for checkpoint in &self.pending_checkpoints {
            if checkpoint.confirmations >= self.min_confirmations {
                new_checkpoints.push((checkpoint.height, checkpoint.hash.clone()));
            }
        }

        for (height, hash) in new_checkpoints {
            self.checkpoints.insert(height, hash.clone());
            self.pending_checkpoints.retain(|cp| cp.height != height);
            println!("✅ 동적 체크포인트 승인: height {}", height);
        }
    }
}

// 기존 Blockchain 구현 유지하면서 확장
impl Blockchain {
    pub const TARGET_BLOCK_TIME: u64 = 600;
    pub const DIFFICULTY_WINDOW: usize = 60;
    pub const DIFFICULTY_ADJUST_WINDOW: usize = 1;
    pub const MIN_BITS: u32 = 16;
    pub const MAX_BITS: u32 = 40;
    pub const MAX_ADJUSTMENT_UP: f64 = 1.05;
    pub const MAX_ADJUSTMENT_DOWN: f64 = 0.95;
    pub const TIMESTAMP_WINDOW: usize = 11;

    // 기존 생성자 유지
    pub fn new() -> Self {
        let mut checkpoint_manager = CheckpointManager::new();
        let genesis_hash = "7b571b9e2c76dfe2678b04fe143aa8a55bc98b68626fa2fa36760c68a6beacef".to_string();
        checkpoint_manager.add_hardcoded_checkpoint(0, genesis_hash);

        let genesis = Block::new(0, "0".to_string(), vec![], Self::MIN_BITS);
        Blockchain {
            chain: vec![genesis],
            block_reward: 100,
            checkpoint_manager,
            security_config: SecurityConfig::default(),
            network_config: None,
            network_checkpoint_manager: None,
        }
    }

    // 새로운 네트워크 설정 기반 생성자 추가
    pub fn new_with_config(config: NetworkConfig) -> Self {
        let genesis = config.create_genesis_block();

        let mut network_checkpoint_manager = NetworkCheckpointManager::new();

        // 제네시스 체크포인트 추가
        let genesis_checkpoint = NetworkCheckpoint {
            height: 0,
            hash: genesis.hash.clone(),
            peer_confirmations: vec![PeerConfirmation {
                peer_id: format!("{}_genesis", config.network_name.replace(" ", "_").to_lowercase()),
                confirmed_at: genesis.timestamp,
                chain_state_hash: genesis.hash.clone(),
                block_count_confirmation: 0,
            }],
            finalized_at: genesis.timestamp,
            total_chainwork: 1,
            confirmation_threshold_met: true,
        };

        network_checkpoint_manager.finalized_checkpoints.insert(0, genesis_checkpoint);

        // 기존 CheckpointManager도 유지
        let mut checkpoint_manager = CheckpointManager::new();
        checkpoint_manager.add_hardcoded_checkpoint(0, genesis.hash.clone());

        Blockchain {
            chain: vec![genesis],
            block_reward: config.calculate_block_reward(1),
            checkpoint_manager,
            security_config: SecurityConfig::default(),
            network_config: Some(config),
            network_checkpoint_manager: Some(network_checkpoint_manager),
        }
    }

    // 기존 load_or_init 유지
    pub fn load_or_init(path: &str) -> Self {
        match crate::storage::load_chain(path) {
            Some(mut bc) => {
                if bc.chain.is_empty() {
                    let genesis = Block::new(0, "0".to_string(), vec![], Self::MIN_BITS);
                    bc.chain.push(genesis);
                    let _ = crate::storage::save_chain(path, &bc);
                }

                bc.checkpoint_manager.process_pending_checkpoints();

                // 네트워크 체크포인트 매니저 정리
                if let Some(ref mut network_manager) = bc.network_checkpoint_manager {
                    network_manager.cleanup_expired_proposals();
                }

                println!("✅ Loaded blockchain (height: {})", bc.height());
                bc
            }
            None => {
                let mut bc = Self::new();
                let _ = crate::storage::save_chain(path, &bc);
                bc
            }
        }
    }

    // 네트워크 체크포인트로 업그레이드하는 메서드
    pub fn upgrade_to_network_checkpoints(&mut self) -> Result<(), String> {
        if self.network_checkpoint_manager.is_some() {
            return Ok(()); // 이미 업그레이드됨
        }

        let mut network_manager = NetworkCheckpointManager::new();

        // 기존 하드코딩된 체크포인트를 네트워크 체크포인트로 변환
        for (height, hash) in &self.checkpoint_manager.checkpoints {
            let checkpoint = NetworkCheckpoint {
                height: *height,
                hash: hash.clone(),
                peer_confirmations: vec![PeerConfirmation {
                    peer_id: "migrated_hardcoded".to_string(),
                    confirmed_at: Utc::now().timestamp() as u64,
                    chain_state_hash: hash.clone(),
                    block_count_confirmation: *height,
                }],
                finalized_at: Utc::now().timestamp() as u64,
                total_chainwork: if *height == 0 { 1 } else { 0 },
                confirmation_threshold_met: true,
            };
            network_manager.finalized_checkpoints.insert(*height, checkpoint);
        }

        self.network_checkpoint_manager = Some(network_manager);
        println!("✅ 체크포인트 시스템이 네트워크 합의 방식으로 업그레이드되었습니다.");
        Ok(())
    }

    // 체크포인트 검증 - 두 방식 모두 지원
    pub fn validate_checkpoint_both(&self, height: u64, hash: &str) -> bool {
        // 네트워크 체크포인트 우선
        if let Some(ref network_manager) = self.network_checkpoint_manager {
            if network_manager.validate_checkpoint(height, hash) {
                return true;
            }
        }

        // 기존 방식 fallback
        self.checkpoint_manager.validate_checkpoint(height, hash)
    }

    // 기존 메서드들 모두 유지
    pub fn calculate_difficulty(&self) -> u32 {
        let chain_len = self.chain.len();

        if chain_len <= 1 {
            return Self::MIN_BITS;
        }

        let window = cmp::min(Self::DIFFICULTY_WINDOW, chain_len - 1);
        if window < 3 {
            return self.chain.last().unwrap().header.bits;
        }

        let blocks: Vec<_> = self.chain.iter()
            .rev()
            .take(window + 1)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        let mut weighted_sum: f64 = 0.0;
        let mut time_sum: i64 = 0;
        let mut weight_sum: f64 = 0.0;
        let mut valid_blocks = 0;

        for i in 1..blocks.len() {
            let time_diff = blocks[i].timestamp as i64 - blocks[i-1].timestamp as i64;

            if time_diff <= 0 {
                continue;
            }

            let solve_time = time_diff.min(Self::TARGET_BLOCK_TIME as i64 * 6).max(1);
            let weight = (valid_blocks + 1) as f64;
            let difficulty = 2_f64.powf(blocks[i].header.bits as f64);

            weighted_sum += difficulty * weight;
            time_sum += solve_time * (weight as i64);
            weight_sum += weight;
            valid_blocks += 1;
        }

        if valid_blocks < 3 || weight_sum == 0.0 || time_sum <= 0 {
            return self.chain.last().unwrap().header.bits;
        }

        let avg_difficulty = weighted_sum / weight_sum;
        let avg_time = time_sum as f64 / weight_sum;

        let adjustment_ratio = (Self::TARGET_BLOCK_TIME as f64 / avg_time)
            .clamp(Self::MAX_ADJUSTMENT_DOWN, Self::MAX_ADJUSTMENT_UP);

        let last_bits = self.chain.last().unwrap().header.bits;
        let new_difficulty = avg_difficulty * adjustment_ratio;
        let target_bits = (new_difficulty.log2()).round() as u32;

        let max_change = self.security_config.difficulty_change_limit;
        let limited_bits = target_bits.clamp(
            last_bits.saturating_sub(max_change),
            last_bits.saturating_add(max_change)
        );

        limited_bits.clamp(Self::MIN_BITS, Self::MAX_BITS)
    }

    pub fn validate_timestamp_strict(&self, block: &Block) -> bool {
        let now = Utc::now().timestamp() as u64;

        if block.timestamp > now + self.security_config.max_future_time {
            println!("❌ 블록이 너무 미래: {} > {}",
                     block.timestamp, now + self.security_config.max_future_time);
            return false;
        }

        if self.chain.len() >= Self::TIMESTAMP_WINDOW {
            let median_time = self.get_median_time_past();
            if block.timestamp <= median_time {
                println!("❌ 블록이 중간값보다 과거: {} <= {}",
                         block.timestamp, median_time);
                return false;
            }
        }

        if let Some(last_block) = self.chain.last() {
            if block.timestamp < last_block.timestamp + self.security_config.min_block_interval {
                println!("❌ 블록 간격이 너무 짧음");
                return false;
            }
        }

        if self.should_adjust_difficulty(block.index) {
            if !self.validate_difficulty_adjustment_timestamp(block) {
                return false;
            }
        }

        true
    }

    fn should_adjust_difficulty(&self, block_index: u64) -> bool {
        block_index > 0 && (block_index % Self::DIFFICULTY_ADJUST_WINDOW as u64 == 0)
    }

    fn validate_difficulty_adjustment_timestamp(&self, block: &Block) -> bool {
        let window_size = cmp::min(Self::DIFFICULTY_WINDOW, self.chain.len());
        if window_size < 2 {
            return true;
        }

        let window_start = self.chain.len().saturating_sub(window_size);
        let time_span = self.chain[self.chain.len()-1].timestamp - self.chain[window_start].timestamp;
        let expected_time = Self::TARGET_BLOCK_TIME * window_size as u64;

        if time_span < expected_time / 6 || time_span > expected_time * 6 {
            println!("❌ 의심스러운 타임스탬프 패턴: span={}, expected={}",
                     time_span, expected_time);
            return false;
        }

        true
    }

    pub fn get_median_time_past(&self) -> u64 {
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
        timestamps[timestamps.len() / 2]
    }

    pub fn validate_difficulty_strict(&self, block: &Block) -> bool {
        let expected_bits = self.calculate_difficulty();

        if block.header.bits != expected_bits {
            println!("❌ 난이도 불일치: {} != {}", block.header.bits, expected_bits);
            return false;
        }

        if let Ok(hash_bytes) = hex::decode(&block.hash) {
            let leading_zeros = Self::count_leading_zero_bits(&hash_bytes);
            if leading_zeros < block.header.bits {
                println!("❌ 해시가 난이도 미달: {} < {}", leading_zeros, block.header.bits);
                return false;
            }
        } else {
            println!("❌ 유효하지 않은 해시 형식");
            return false;
        }

        true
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

    pub fn validate_against_attacks(&self, new_chain: &Blockchain) -> bool {
        let fork_point = self.find_fork_point(new_chain);
        let reorg_depth = self.height().saturating_sub(fork_point);

        if reorg_depth > self.security_config.max_reorg_depth {
            println!("❌ 재구성 깊이 초과: {} > {}", reorg_depth, self.security_config.max_reorg_depth);
            return false;
        }

        // 체크포인트 검증 - 두 방식 모두 확인
        for (height, expected_hash) in &self.checkpoint_manager.checkpoints {
            if let Some(block) = new_chain.chain.get(*height as usize) {
                if !new_chain.validate_checkpoint_both(*height, &block.hash) {
                    return false;
                }
            }
        }

        if let Some(ref network_manager) = self.network_checkpoint_manager {
            for (height, checkpoint) in &network_manager.finalized_checkpoints {
                if let Some(block) = new_chain.chain.get(*height as usize) {
                    if block.hash != checkpoint.hash {
                        println!("❌ 네트워크 체크포인트 위반: height {}", height);
                        return false;
                    }
                }
            }
        }

        if !self.validate_timestamp_consistency(new_chain, fork_point) {
            return false;
        }

        if !self.validate_chainwork_legitimacy(new_chain) {
            return false;
        }

        true
    }

    fn find_fork_point(&self, other: &Blockchain) -> usize {
        let min_len = self.chain.len().min(other.chain.len());

        for i in (0..min_len).rev() {
            if self.chain[i].hash == other.chain[i].hash {
                return i;
            }
        }
        0
    }

    fn validate_timestamp_consistency(&self, new_chain: &Blockchain, fork_point: usize) -> bool {
        if fork_point >= new_chain.chain.len().min(self.chain.len()) {
            return true;
        }

        for i in (fork_point + 1)..new_chain.chain.len().min(self.chain.len()) {
            let new_block = &new_chain.chain[i];
            let old_block = &self.chain[i];

            if new_block.timestamp + 300 < old_block.timestamp {
                println!("❌ 의심스러운 타임스탬프: 새 체인이 너무 빨름");
                return false;
            }
        }

        if new_chain.chain.len() > fork_point + 10 {
            let fork_blocks = &new_chain.chain[(fork_point + 1)..];
            let mut time_diffs = Vec::new();

            for i in 1..fork_blocks.len() {
                let diff = fork_blocks[i].timestamp.saturating_sub(fork_blocks[i-1].timestamp);
                time_diffs.push(diff);
            }

            if !time_diffs.is_empty() {
                let avg_time = time_diffs.iter().sum::<u64>() / time_diffs.len() as u64;

                if avg_time < Self::TARGET_BLOCK_TIME / 10 {
                    println!("❌ 포크 체인의 평균 블록 시간이 너무 짧음: {}초", avg_time);
                    return false;
                }
            }
        }

        true
    }

    fn validate_chainwork_legitimacy(&self, new_chain: &Blockchain) -> bool {
        let my_work = self.calculate_chainwork();
        let new_work = new_chain.calculate_chainwork();

        let work_ratio = new_work as f64 / my_work.max(1) as f64;

        if work_ratio > 10.0 {
            println!("❌ 새 체인의 작업량이 비현실적으로 높음: 비율 {:.2}", work_ratio);
            return false;
        }

        true
    }

    pub fn add_validated_block(&mut self, block: Block, path: &str) -> bool {
        let expected_prev_hash = self.last_hash();
        if block.prev_hash != expected_prev_hash {
            println!("❌ 잘못된 이전 해시: {} != {}", block.prev_hash, expected_prev_hash);
            return false;
        }

        let expected_index = self.chain.len() as u64;
        if block.index != expected_index {
            println!("❌ 잘못된 블록 인덱스: {} != {}", block.index, expected_index);
            return false;
        }

        if !self.validate_timestamp_strict(&block) {
            return false;
        }

        if !self.validate_difficulty_strict(&block) {
            return false;
        }

        // 체크포인트 검증 - 두 방식 모두 확인
        if !self.validate_checkpoint_both(block.index, &block.hash) {
            return false;
        }

        if !block.is_valid() {
            println!("❌ 유효하지 않은 블록 해시");
            return false;
        }

        if !self.validate_block_transactions(&block) {
            return false;
        }

        self.chain.push(block.clone());

        // 기존 체크포인트 시스템
        if self.checkpoint_manager.should_create_checkpoint(block.index) {
            self.checkpoint_manager.add_pending_checkpoint(block.index, block.hash.clone());
        }

        // 네트워크 체크포인트 시스템
        if let Some(ref network_manager) = self.network_checkpoint_manager {
            if network_manager.should_propose_checkpoint(block.index) {
                println!("체크포인트 제안 가능: height {}", block.index);
            }
        }

        // 네트워크 설정에 따른 블록 보상 업데이트
        if let Some(ref config) = self.network_config {
            self.block_reward = config.calculate_block_reward(block.index);
        }

        let _ = crate::storage::save_chain(path, self);

        println!("✅ 블록 추가됨: height {}, hash {}", block.index, &block.hash[..16]);
        true
    }

    fn validate_block_transactions(&self, block: &Block) -> bool {
        for tx in &block.txs {
            if tx.amount == 0 && tx.from != "genesis" {
                println!("❌ 0 금액 트랜잭션 (제네시스 제외)");
                return false;
            }

            if tx.from != "network" && tx.from != "genesis" {
                let balance = self.balance_of(&tx.from);
                if balance < tx.amount as i64 {
                    println!("❌ 잔액 부족: {} < {}", balance, tx.amount);
                    return false;
                }
            }
        }

        true
    }

    pub fn replace_with_stronger_chain(&mut self, other: &Blockchain, path: &str) -> bool {
        if !other.is_stronger_than(self) {
            return false;
        }

        if !self.validate_against_attacks(other) {
            println!("❌ 보안 검증 실패");
            return false;
        }

        if !self.validate_complete_chain(other) {
            println!("❌ 체인 무결성 검증 실패");
            return false;
        }

        let old_height = self.height();
        let new_height = other.height();

        self.chain = other.chain.clone();
        self.checkpoint_manager = other.checkpoint_manager.clone();

        // 네트워크 관련 정보도 복사
        self.network_config = other.network_config.clone();
        self.network_checkpoint_manager = other.network_checkpoint_manager.clone();

        let _ = crate::storage::save_chain(path, self);

        println!("🔄 체인 교체됨: height {} → {}", old_height, new_height);
        true
    }

    fn validate_complete_chain(&self, chain: &Blockchain) -> bool {
        if chain.chain.is_empty() {
            return false;
        }

        let genesis = &chain.chain[0];
        if genesis.index != 0 || genesis.prev_hash != "0" {
            println!("❌ 잘못된 제네시스 블록");
            return false;
        }

        for i in 1..chain.chain.len() {
            let current = &chain.chain[i];
            let prev = &chain.chain[i - 1];

            if current.index != prev.index + 1 {
                println!("❌ 블록 인덱스 불연속: {} -> {}", prev.index, current.index);
                return false;
            }

            if current.prev_hash != prev.hash {
                println!("❌ 해시 체인 불일치: 블록 {}", current.index);
                return false;
            }

            if current.timestamp < prev.timestamp {
                println!("❌ 타임스탬프 역전: 블록 {}", current.index);
                return false;
            }

            if !current.is_valid() {
                println!("❌ 무효한 블록: {}", current.index);
                return false;
            }

            if !chain.validate_checkpoint_both(current.index, &current.hash) {
                return false;
            }
        }

        true
    }

    pub fn get_advanced_network_stats(&self) -> NetworkStats {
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

        let security_score = self.calculate_security_score();

        NetworkStats {
            current_difficulty: self.chain.last().map(|b| b.header.bits).unwrap_or(Self::MIN_BITS),
            average_block_time: avg_time,
            median_block_time: median_time,
            network_hashrate: hashrate,
            blocks_in_window: window,
            chain_work: self.calculate_chainwork(),
            security_score,
        }
    }

    fn calculate_security_score(&self) -> f64 {
        let mut score = 0.0;

        score += (self.height() as f64 / 1000.0).min(2.0);

        let total_checkpoints = self.checkpoint_manager.checkpoints.len()
            + self.network_checkpoint_manager.as_ref()
            .map(|nm| nm.finalized_checkpoints.len())
            .unwrap_or(0);
        score += (total_checkpoints as f64 / 10.0).min(2.0);

        if self.chain.len() > 10 {
            let recent_difficulties: Vec<u32> = self.chain.iter()
                .rev()
                .take(10)
                .map(|b| b.header.bits)
                .collect();

            let variance = Self::calculate_variance(&recent_difficulties);
            score += (2.0 - variance / 5.0).max(0.0);
        }

        if self.chain.len() > 5 {
            let mut consistent = true;
            for i in 1..self.chain.len().min(20) {
                let current = &self.chain[self.chain.len() - i];
                let prev = &self.chain[self.chain.len() - i - 1];

                if current.timestamp <= prev.timestamp {
                    consistent = false;
                    break;
                }
            }
            if consistent { score += 2.0; }
        }

        if self.security_config.max_reorg_depth <= 100 { score += 0.5; }
        if self.security_config.timestamp_tolerance <= 120 { score += 0.5; }
        if self.security_config.difficulty_change_limit <= 1 { score += 0.5; }
        if self.security_config.min_peer_agreement >= 0.67 { score += 0.5; }

        score.min(10.0)
    }

    fn calculate_variance(values: &[u32]) -> f64 {
        if values.len() < 2 { return 0.0; }

        let mean = values.iter().sum::<u32>() as f64 / values.len() as f64;
        let variance = values.iter()
            .map(|&x| (x as f64 - mean).powi(2))
            .sum::<f64>() / values.len() as f64;

        variance.sqrt()
    }

    // 기존 메서드들 유지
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

    pub fn get_difficulty_info(&self) -> (u32, u64, f64) {
        let bits = if self.chain.is_empty() {
            Self::MIN_BITS
        } else {
            self.calculate_difficulty()
        };

        let target = 2_u64.pow(bits);

        let stats = self.get_advanced_network_stats();
        let estimated_time = if stats.network_hashrate > 0.0 {
            target as f64 / stats.network_hashrate
        } else {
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
}

// 네트워크별 블록체인 초기화 함수
pub fn init_blockchain_for_network(network_type: &str) -> (Blockchain, NetworkConfig) {
    let config = match network_type.to_lowercase().as_str() {
        "mainnet" => NetworkConfig::mainnet(),
        "testnet" => NetworkConfig::testnet(),
        "localnet" | "dev" | "local" => NetworkConfig::localnet(),
        _ => {
            println!("알 수 없는 네트워크 타입: {}. localnet으로 설정합니다.", network_type);
            NetworkConfig::localnet()
        },
    };

    config.print_network_info();

    let blockchain = Blockchain::new_with_config(config.clone());

    (blockchain, config)
}

// 기존 호환성을 위한 From 구현
impl From<CheckpointManager> for NetworkCheckpointManager {
    fn from(old_manager: CheckpointManager) -> Self {
        let mut new_manager = NetworkCheckpointManager::new();

        for (height, hash) in old_manager.checkpoints {
            let checkpoint = NetworkCheckpoint {
                height,
                hash,
                peer_confirmations: vec![PeerConfirmation {
                    peer_id: "migrated".to_string(),
                    confirmed_at: Utc::now().timestamp() as u64,
                    chain_state_hash: "legacy".to_string(),
                    block_count_confirmation: height,
                }],
                finalized_at: Utc::now().timestamp() as u64,
                total_chainwork: 0,
                confirmation_threshold_met: true,
            };
            new_manager.finalized_checkpoints.insert(height, checkpoint);
        }

        new_manager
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