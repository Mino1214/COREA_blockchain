use serde::{Serialize, Deserialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH, Duration, Instant};
use tokio::time::timeout;
use crate::blockchain::{Blockchain, CheckpointManager, NetworkCheckpoint, PeerVote, SecurityConfig};
use crate::miner::MinerState;
use crate::block::Block;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum P2PMessage {
    // 기본 블록체인 메시지
    NewBlock {
        block: Block,
        chainwork: u128,
        height: u64,
        timestamp_median: u64,
        sender_reputation: f64,
    },

    ChainRequest {
        start_height: u64,
        max_blocks: usize,
        requester_id: String,
    },

    ChainResponse {
        blocks: Vec<Block>,
        total_chainwork: u128,
        sender_id: String,
        is_complete: bool,
    },

    // 노드 발견 및 네트워킹
    NodeAnnouncement {
        node_id: String,
        node_type: NodeType,
        services: Vec<Service>,
        address: String,
        version: String,
        timestamp: u64,
        signature: Option<String>,
    },

    PeerRequest {
        requester_id: String,
        max_peers: usize,
        node_services: Vec<Service>,
    },

    PeerResponse {
        peers: Vec<PeerInfo>,
        sender_id: String,
    },

    // 풀 관련 메시지
    PoolJoinRequest {
        miner_address: String,
        hashrate: u64,
        miner_id: String,
    },

    PoolJoinResponse {
        accepted: bool,
        pool_config: Option<PoolConfig>,
        rejection_reason: Option<String>,
    },

    MiningWork {
        work: MiningWork,
        pool_id: String,
        difficulty: u32,
        expires_at: u64,
    },

    MiningResult {
        result: MiningResult,
        work_id: String,
        miner_id: String,
    },

    // 보안 및 검증 메시지
    SecurityAlert {
        alert_type: SecurityAlertType,
        description: String,
        severity: AlertSeverity,
        reporter_id: String,
        timestamp: u64,
        affected_blocks: Vec<u64>,
    },

    CheckpointProposal {
        height: u64,
        hash: String,
        proposer_id: String,
        signatures: Vec<CheckpointSignature>,
    },

    CheckpointVote {
        height: u64,
        hash: String,
        vote: bool,
        voter_id: String,
        signature: String,
    },

    // 네트워크 상태 및 통계
    NetworkStatsRequest {
        requester_id: String,
    },

    NetworkStatsResponse {
        stats: NetworkStats,
        node_count: usize,
        total_hashrate: f64,
        sender_id: String,
    },

    // 트랜잭션 풀
    TransactionBroadcast {
        transactions: Vec<crate::tx::Tx>,
        sender_id: String,
    },

    TransactionRequest {
        tx_hashes: Vec<String>,
        requester_id: String,
    },

    // 핑/퐁 및 연결 상태
    Ping {
        sender_id: String,
        timestamp: u64,
        nonce: u64,
    },

    Pong {
        original_nonce: u64,
        sender_id: String,
        timestamp: u64,
    },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum CheckpointMessage {
    ProposeCheckpoint {
        height: u64,
        hash: String,
        proposer_id: String,
        chainwork: u128,
    },
    VoteCheckpoint {
        vote: PeerVote,
    },
    CheckpointFinalized {
        height: u64,
        hash: String,
        confirmations: usize,
    },
    RequestCheckpointState {
        from_height: u64,
        to_height: u64,
    },
    CheckpointStateResponse {
        checkpoints: Vec<NetworkCheckpoint>,
    },
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use crate::blockchain::NetworkCheckpointManager;
    use super::*;

    #[test]
    fn test_checkpoint_proposal() {
        let mut manager = NetworkCheckpointManager::new();

        let result = manager.propose_checkpoint(
            1000,
            "test_hash".to_string(),
            "peer_1".to_string(),
            12345
        );

        assert!(result.is_ok());
        assert!(manager.pending_proposals.contains_key(&1000));
    }

    #[test]
    fn test_consensus_mechanism() {
        let mut manager = NetworkCheckpointManager::new();
        manager.required_peer_agreement = 0.67;
        manager.min_participating_peers = 3;

        // 체크포인트 제안
        manager.propose_checkpoint(1000, "consensus_hash".to_string(), "peer_1".to_string(), 10000).unwrap();

        // 피어들이 투표
        let votes = vec![
            PeerVote {
                peer_id: "peer_1".to_string(),
                height: 1000,
                hash: "consensus_hash".to_string(),
                chainwork: 10000,
                timestamp: Utc::now().timestamp() as u64,
                signature: vec![],
            },
            PeerVote {
                peer_id: "peer_2".to_string(),
                height: 1000,
                hash: "consensus_hash".to_string(),
                chainwork: 10000,
                timestamp: Utc::now().timestamp() as u64,
                signature: vec![],
            },
            PeerVote {
                peer_id: "peer_3".to_string(),
                height: 1000,
                hash: "consensus_hash".to_string(),
                chainwork: 10000,
                timestamp: Utc::now().timestamp() as u64,
                signature: vec![],
            },
        ];

        for vote in votes {
            manager.receive_peer_vote(vote).unwrap();
        }

        // 체크포인트가 확정되었는지 확인
        assert!(manager.validate_checkpoint(1000, "consensus_hash"));
        assert!(!manager.pending_proposals.contains_key(&1000));
    }

    #[test]
    fn test_long_range_attack_detection() {
        let mut manager = NetworkCheckpointManager::new();

        // 체크포인트 추가
        let checkpoint = NetworkCheckpoint {
            height: 1000,
            hash: "checkpoint_hash".to_string(),
            peer_confirmations: vec![],
            finalized_at: Utc::now().timestamp() as u64,
            total_chainwork: 50000,
            confirmation_threshold_met: true,
        };
        manager.finalized_checkpoints.insert(1000, checkpoint);

        // 체크포인트보다 이전 시점에서 포크 시도
        assert!(manager.detect_long_range_attack(500, 2000));

        // 체크포인트 이후 포크는 허용
        assert!(!manager.detect_long_range_attack(1500, 2000));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeType {
    BootstrapNode,
    FullNode,
    MiningNode,
    LightNode,
    PoolOperator,
    Validator,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Service {
    FullNode,         // 전체 블록체인 보관
    MiningPool,       // 마이닝 풀 운영
    Validator,        // 블록 검증
    Bootstrap,        // 부트스트랩 노드
    ChainSyncService, // 체인 동기화 서비스
    TransactionRelay, // 트랜잭션 중계
    ArchiveNode,      // 아카이브 노드 (모든 기록 보관)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub node_id: String,
    pub address: String,
    pub services: Vec<Service>,
    pub last_seen: u64,
    pub reputation: f64,
    pub latency: Option<u64>,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolConfig {
    pub pool_id: String,
    pub fee_percentage: f64,
    pub payout_threshold: u64,
    pub difficulty_target: u32,
    pub work_update_interval: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiningWork {
    pub work_id: String,
    pub prev_hash: String,
    pub merkle_root: String,
    pub timestamp: u64,
    pub bits: u32,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiningResult {
    pub work_id: String,
    pub nonce: u64,
    pub hash: String,
    pub meets_target: bool,
    pub hashrate: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SecurityAlertType {
    SuspiciousBlockPattern,
    TimestampAnomaly,
    DifficultyManipulation,
    LongRangeAttack,
    DoubleSpending,
    EclipseAttack,
    SybilAttack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
    Emergency,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointSignature {
    pub signer_id: String,
    pub signature: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStats {
    pub total_nodes: usize,
    pub active_miners: usize,
    pub network_hashrate: f64,
    pub avg_block_time: f64,
    pub chain_height: u64,
    pub total_chainwork: u128,
    pub security_alerts_24h: usize,
}

#[derive(Clone)]
pub struct P2PState {
    pub chain: Arc<Mutex<Blockchain>>,
    pub miner_state: Arc<Mutex<MinerState>>,
    pub peers: Arc<Mutex<HashMap<String, PeerConnection>>>,
    pub security_monitor: Arc<Mutex<NetworkSecurityMonitor>>,
    pub message_cache: Arc<Mutex<MessageCache>>,
    pub node_id: String,
    pub node_services: Vec<Service>,
}

#[derive(Debug, Clone)]
pub struct PeerConnection {
    pub info: PeerInfo,
    pub connection_state: ConnectionState,
    pub last_message: u64,
    pub message_count: u64,
    pub failed_attempts: u32,
    pub bandwidth_usage: BandwidthStats,
}

#[derive(Debug, Clone)]
pub enum ConnectionState {
    Connected,
    Connecting,
    Disconnected,
    Banned,
}

#[derive(Debug, Clone, Default)]
pub struct BandwidthStats {
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub messages_sent: u64,
    pub messages_received: u64,
    pub last_reset: u64,
}

#[derive(Debug)]
pub struct NetworkSecurityMonitor {
    pub security_alerts: Vec<SecurityAlert>,
    pub suspicious_peers: HashSet<String>,
    pub blacklisted_peers: HashSet<String>,
    pub checkpoint_votes: HashMap<u64, CheckpointVoting>,
    pub attack_detection: AttackDetection,
}

#[derive(Debug)]
pub struct SecurityAlert {
    pub alert_type: SecurityAlertType,
    pub severity: AlertSeverity,
    pub description: String,
    pub reporter_id: String,
    pub timestamp: u64,
    pub confirmed_by: Vec<String>,
}

#[derive(Debug)]
pub struct CheckpointVoting {
    pub height: u64,
    pub proposed_hash: String,
    pub votes_for: HashMap<String, String>,  // node_id -> signature
    pub votes_against: HashMap<String, String>,
    pub proposal_timestamp: u64,
}

#[derive(Debug, Default)]
pub struct AttackDetection {
    pub eclipse_detection: EclipseDetection,
    pub sybil_detection: SybilDetection,
    pub long_range_detection: LongRangeDetection,
}

#[derive(Debug, Default)]
pub struct EclipseDetection {
    pub isolated_peers: HashSet<String>,
    pub last_new_peer: u64,
    pub peer_diversity_score: f64,
}

#[derive(Debug, Default)]
pub struct SybilDetection {
    pub similar_nodes: HashMap<String, Vec<String>>,
    pub creation_time_clusters: Vec<Vec<String>>,
    pub behavior_patterns: HashMap<String, Vec<f64>>,
}

#[derive(Debug, Default)]
pub struct LongRangeDetection {
    pub competing_chains: Vec<CompetingChain>,
    pub chain_divergence_points: HashMap<u64, Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct CompetingChain {
    pub chain_id: String,
    pub fork_point: u64,
    pub chain_work: u128,
    pub reporters: Vec<String>,
    pub first_seen: u64,
}

#[derive(Debug)]
pub struct MessageCache {
    pub seen_messages: HashMap<String, u64>,
    pub block_announcements: HashMap<String, u64>,
    pub cleanup_interval: u64,
    pub last_cleanup: u64,
}

impl P2PState {
    pub fn new(chain: Arc<Mutex<Blockchain>>, miner_state: Arc<Mutex<MinerState>>) -> Self {
        let node_id = format!("node_{}",
                              SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs());

        P2PState {
            chain,
            miner_state,
            peers: Arc::new(Mutex::new(HashMap::new())),
            security_monitor: Arc::new(Mutex::new(NetworkSecurityMonitor::new())),
            message_cache: Arc::new(Mutex::new(MessageCache::new())),
            node_id,
            node_services: vec![Service::FullNode, Service::Validator],
        }
    }

    pub fn add_peer(&self, address: String) {
        let peer_info = PeerInfo {
            node_id: format!("peer_{}", address),
            address: address.clone(),
            services: vec![],
            last_seen: current_timestamp(),
            reputation: 5.0, // 중간값으로 시작
            latency: None,
            version: "1.0.0".to_string(),
        };

        let connection = PeerConnection {
            info: peer_info,
            connection_state: ConnectionState::Connecting,
            last_message: current_timestamp(),
            message_count: 0,
            failed_attempts: 0,
            bandwidth_usage: BandwidthStats::default(),
        };

        let mut peers = self.peers.lock().unwrap();
        peers.insert(address, connection);
    }

    pub async fn handle_message(&self, message: P2PMessage, sender_addr: &str) -> Option<P2PMessage> {
        // 메시지 검증 및 처리
        if !self.validate_message(&message, sender_addr).await {
            return None;
        }

        // 중복 메시지 체크
        if self.is_duplicate_message(&message).await {
            return None;
        }

        match message {
            P2PMessage::NewBlock { block, chainwork, height, timestamp_median, sender_reputation } => {
                self.handle_new_block(block, chainwork, height, timestamp_median, sender_reputation, sender_addr).await
            },

            P2PMessage::ChainRequest { start_height, max_blocks, requester_id } => {
                self.handle_chain_request(start_height, max_blocks, requester_id).await
            },

            P2PMessage::ChainResponse { blocks, total_chainwork, sender_id, is_complete } => {
                self.handle_chain_response(blocks, total_chainwork, sender_id, is_complete).await;
                None
            },

            P2PMessage::NodeAnnouncement { node_id, node_type, services, address, version, timestamp, signature } => {
                self.handle_node_announcement(node_id, node_type, services, address, version, timestamp, signature).await;
                None
            },

            P2PMessage::PeerRequest { requester_id, max_peers, node_services } => {
                self.handle_peer_request(requester_id, max_peers, node_services).await
            },

            P2PMessage::SecurityAlert { alert_type, description, severity, reporter_id, timestamp, affected_blocks } => {
                self.handle_security_alert(alert_type, description, severity, reporter_id, timestamp, affected_blocks).await;
                None
            },

            P2PMessage::CheckpointProposal { height, hash, proposer_id, signatures } => {
                self.handle_checkpoint_proposal(height, hash, proposer_id, signatures).await
            },

            P2PMessage::CheckpointVote { height, hash, vote, voter_id, signature } => {
                self.handle_checkpoint_vote(height, hash, vote, voter_id, signature).await;
                None
            },

            P2PMessage::Ping { sender_id, timestamp, nonce } => {
                Some(P2PMessage::Pong {
                    original_nonce: nonce,
                    sender_id: self.node_id.clone(),
                    timestamp: current_timestamp(),
                })
            },

            P2PMessage::Pong { original_nonce, sender_id, timestamp } => {
                self.handle_pong(original_nonce, sender_id, timestamp, sender_addr).await;
                None
            },

            _ => {
                println!("처리되지 않은 메시지 타입: {:?}", message);
                None
            }
        }
    }

    async fn validate_message(&self, message: &P2PMessage, sender_addr: &str) -> bool {
        // 기본 메시지 검증
        match message {
            P2PMessage::NewBlock { block, .. } => {
                // 블록 기본 검증
                if !block.is_valid() {
                    self.report_security_issue(
                        SecurityAlertType::SuspiciousBlockPattern,
                        format!("Invalid block from {}", sender_addr),
                        AlertSeverity::Warning
                    ).await;
                    return false;
                }

                // 타임스탬프 검증
                let now = current_timestamp();
                if block.timestamp > now + 300 { // 5분 미래 허용
                    self.report_security_issue(
                        SecurityAlertType::TimestampAnomaly,
                        format!("Block with future timestamp from {}", sender_addr),
                        AlertSeverity::Warning
                    ).await;
                    return false;
                }

                true
            },

            P2PMessage::NodeAnnouncement { timestamp, .. } => {
                let now = current_timestamp();
                // 24시간 이내의 공지만 유효
                now.saturating_sub(*timestamp) < 86400
            },

            _ => true, // 다른 메시지는 기본 통과
        }
    }

    async fn is_duplicate_message(&self, message: &P2PMessage) -> bool {
        let message_hash = self.calculate_message_hash(message);
        let mut cache = self.message_cache.lock().unwrap();

        let now = current_timestamp();

        // 중복 체크 (1시간 내)
        if let Some(&timestamp) = cache.seen_messages.get(&message_hash) {
            if now - timestamp < 3600 {
                return true;
            }
        }

        // 새 메시지 등록
        cache.seen_messages.insert(message_hash, now);

        // 오래된 메시지 정리
        if now - cache.last_cleanup > cache.cleanup_interval {
            cache.cleanup_old_messages(now);
            cache.last_cleanup = now;
        }

        false
    }

    fn calculate_message_hash(&self, message: &P2PMessage) -> String {
        use sha2::{Digest, Sha256};
        let serialized = serde_json::to_string(message).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(serialized.as_bytes());
        hex::encode(hasher.finalize())
    }

    async fn handle_new_block(&self, block: Block, chainwork: u128, height: u64,
                              timestamp_median: u64, sender_reputation: f64, sender_addr: &str) -> Option<P2PMessage> {
        // 발신자 평판 체크
        if sender_reputation < 3.0 {
            println!("낮은 평판의 노드에서 블록 수신: {}", sender_addr);
            return None;
        }

        // 체인워크 검증
        let current_work = {
            let chain = self.chain.lock().unwrap();
            chain.calculate_chainwork()
        };

        if chainwork <= current_work {
            return None; // 더 강한 체인이 아님
        }

        // 블록 추가 시도
        let mut chain = self.chain.lock().unwrap();
        let mut miner = self.miner_state.lock().unwrap();

        // 타임스탬프 중간값 검증
        if timestamp_median > 0 {
            let our_median = chain.get_median_time_past();
            if timestamp_median.abs_diff(our_median) > 1800 { // 30분 차이
                self.report_security_issue(
                    SecurityAlertType::TimestampAnomaly,
                    format!("Median timestamp mismatch: {} vs {}", timestamp_median, our_median),
                    AlertSeverity::Warning
                ).await;
            }
        }

        if chain.add_validated_block(block.clone(), "./data/chain.json") {
            miner.chain = chain.clone();
            println!("새 블록 추가됨: height {}", height);

            // 체크포인트 제안 고려
            if chain.checkpoint_manager.should_create_checkpoint(height) {
                return Some(P2PMessage::CheckpointProposal {
                    height,
                    hash: block.hash.clone(),
                    proposer_id: self.node_id.clone(),
                    signatures: vec![],
                });
            }
        }

        None
    }

    async fn handle_chain_request(&self, start_height: u64, max_blocks: usize, requester_id: String) -> Option<P2PMessage> {
        let chain = self.chain.lock().unwrap();

        let start_idx = start_height as usize;
        let end_idx = (start_idx + max_blocks).min(chain.chain.len());

        if start_idx >= chain.chain.len() {
            return None;
        }

        let blocks = chain.chain[start_idx..end_idx].to_vec();
        let is_complete = end_idx >= chain.chain.len();

        Some(P2PMessage::ChainResponse {
            blocks,
            total_chainwork: chain.calculate_chainwork(),
            sender_id: self.node_id.clone(),
            is_complete,
        })
    }

    async fn handle_chain_response(&self, blocks: Vec<Block>, total_chainwork: u128,
                                   sender_id: String, _is_complete: bool) {
        if blocks.is_empty() {
            return;
        }

        // 임시 체인 생성 및 검증
        let mut temp_blockchain = {
            let chain = self.chain.lock().unwrap();
            chain.clone()
        };

        // 블록들을 임시 체인에 추가
        let mut valid_blocks = 0;
        for block in blocks {
            if temp_blockchain.add_validated_block(block, "") {
                valid_blocks += 1;
            } else {
                // 무효한 블록 발견 - 발신자 평판 하락
                self.decrease_peer_reputation(&sender_id, 1.0).await;
                break;
            }
        }

        // 체인이 더 강하면 교체
        if temp_blockchain.calculate_chainwork() > total_chainwork.saturating_sub(1000) {
            let mut chain = self.chain.lock().unwrap();
            let mut miner = self.miner_state.lock().unwrap();

            if chain.replace_with_stronger_chain(&temp_blockchain, "./data/chain.json") {
                miner.chain = chain.clone();
                println!("체인 교체됨 - {} 블록 추가", valid_blocks);

                // 발신자 평판 상승
                self.increase_peer_reputation(&sender_id, 0.5).await;
            }
        }
    }

    async fn handle_node_announcement(&self, node_id: String, _node_type: NodeType,
                                      services: Vec<Service>, address: String, version: String,
                                      timestamp: u64, _signature: Option<String>) {
        // Sybil 공격 감지
        {
            let mut security = self.security_monitor.lock().unwrap();
            security.attack_detection.sybil_detection.check_similar_node(&node_id, &address, timestamp);
        }

        // 피어 정보 업데이트
        let peer_info = PeerInfo {
            node_id: node_id.clone(),
            address: address.clone(),
            services,
            last_seen: timestamp,
            reputation: 5.0,
            latency: None,
            version,
        };

        let connection = PeerConnection {
            info: peer_info,
            connection_state: ConnectionState::Connected,
            last_message: current_timestamp(),
            message_count: 0,
            failed_attempts: 0,
            bandwidth_usage: BandwidthStats::default(),
        };

        let mut peers = self.peers.lock().unwrap();
        peers.insert(address, connection);
    }

    async fn handle_peer_request(&self, requester_id: String, max_peers: usize,
                                 _node_services: Vec<Service>) -> Option<P2PMessage> {
        let peers = self.peers.lock().unwrap();

        let peer_list: Vec<PeerInfo> = peers.values()
            .filter(|conn| matches!(conn.connection_state, ConnectionState::Connected))
            .filter(|conn| conn.info.reputation >= 3.0) // 평판 필터
            .take(max_peers)
            .map(|conn| conn.info.clone())
            .collect();

        Some(P2PMessage::PeerResponse {
            peers: peer_list,
            sender_id: self.node_id.clone(),
        })
    }

    async fn handle_security_alert(&self, alert_type: SecurityAlertType, description: String,
                                   severity: AlertSeverity, reporter_id: String,
                                   timestamp: u64, affected_blocks: Vec<u64>) {
        let alert = SecurityAlert {
            alert_type: alert_type.clone(),
            severity: severity.clone(),
            description: description.clone(),
            reporter_id: reporter_id.clone(),
            timestamp,
            confirmed_by: vec![],
        };

        let mut security = self.security_monitor.lock().unwrap();
        security.security_alerts.push(alert);

        // 심각한 경고의 경우 추가 조치
        match severity {
            AlertSeverity::Critical | AlertSeverity::Emergency => {
                println!("🚨 심각한 보안 경고: {:?} - {}", alert_type, description);

                // 영향받은 블록들 검증
                for block_height in affected_blocks {
                    self.verify_block_security(block_height).await;
                }
            },
            _ => {}
        }

        // 보고자 평판 업데이트 (유효한 경고의 경우)
        if self.validate_security_alert(&alert_type, &description).await {
            self.increase_peer_reputation(&reporter_id, 0.2).await;
        }
    }

    async fn handle_checkpoint_proposal(&self, height: u64, hash: String,
                                        proposer_id: String, signatures: Vec<CheckpointSignature>) -> Option<P2PMessage> {
        // 체크포인트 제안 검증
        let chain = self.chain.lock().unwrap();

        if let Some(block) = chain.chain.get(height as usize) {
            if block.hash == hash {
                // 유효한 체크포인트 제안
                let mut security = self.security_monitor.lock().unwrap();

                let voting = CheckpointVoting {
                    height,
                    proposed_hash: hash.clone(),
                    votes_for: HashMap::new(),
                    votes_against: HashMap::new(),
                    proposal_timestamp: current_timestamp(),
                };

                security.checkpoint_votes.insert(height, voting);

                // 찬성 투표 반환
                return Some(P2PMessage::CheckpointVote {
                    height,
                    hash,
                    vote: true,
                    voter_id: self.node_id.clone(),
                    signature: "signature_placeholder".to_string(),
                });
            }
        }

        // 잘못된 체크포인트 제안 - 반대 투표
        Some(P2PMessage::CheckpointVote {
            height,
            hash,
            vote: false,
            voter_id: self.node_id.clone(),
            signature: "signature_placeholder".to_string(),
        })
    }

    async fn handle_checkpoint_vote(&self, height: u64, hash: String, vote: bool,
                                    voter_id: String, signature: String) {
        let mut security = self.security_monitor.lock().unwrap();

        if let Some(voting) = security.checkpoint_votes.get_mut(&height) {
            if voting.proposed_hash == hash {
                if vote {
                    voting.votes_for.insert(voter_id, signature);
                } else {
                    voting.votes_against.insert(voter_id, signature);
                }

                // 충분한 투표가 모이면 체크포인트 확정
                let total_votes = voting.votes_for.len() + voting.votes_against.len();
                if total_votes >= 10 && voting.votes_for.len() > voting.votes_against.len() * 2 {
                    // 2/3 이상 찬성 시 체크포인트 추가
                    let mut chain = self.chain.lock().unwrap();
                    chain.checkpoint_manager.add_pending_checkpoint(height, hash);
                    println!("체크포인트 승인됨: height {}", height);
                }
            }
        }
    }

    async fn handle_pong(&self, original_nonce: u64, sender_id: String,
                         timestamp: u64, sender_addr: &str) {
        let now = current_timestamp();
        let latency = now.saturating_sub(timestamp);

        // 피어 연결 상태 업데이트
        let mut peers = self.peers.lock().unwrap();
        if let Some(peer) = peers.get_mut(sender_addr) {
            peer.info.latency = Some(latency);
            peer.info.last_seen = now;
            peer.last_message = now;

            // 짧은 지연시간은 평판 향상
            if latency < 1000 { // 1초 미만
                self.increase_peer_reputation(&sender_id, 0.1).await;
            }
        }
    }

    async fn report_security_issue(&self, alert_type: SecurityAlertType,
                                   description: String, severity: AlertSeverity) {
        let alert = SecurityAlert {
            alert_type,
            severity,
            description,
            reporter_id: self.node_id.clone(),
            timestamp: current_timestamp(),
            confirmed_by: vec![],
        };

        let mut security = self.security_monitor.lock().unwrap();
        security.security_alerts.push(alert);
    }

    async fn verify_block_security(&self, _block_height: u64) {
        // 블록 보안 검증 로직
        // 실제 구현에서는 해당 블록의 타임스탬프, 난이도, 해시 등을 재검증
    }

    async fn validate_security_alert(&self, _alert_type: &SecurityAlertType,
                                     _description: &str) -> bool {
        // 보안 경고의 유효성 검증
        // 실제 구현에서는 더 정교한 검증 로직 필요
        true
    }

    async fn increase_peer_reputation(&self, peer_id: &str, amount: f64) {
        let mut peers = self.peers.lock().unwrap();
        for peer in peers.values_mut() {
            if peer.info.node_id == peer_id {
                peer.info.reputation = (peer.info.reputation + amount).min(10.0);
                break;
            }
        }
    }

    async fn decrease_peer_reputation(&self, peer_id: &str, amount: f64) {
        let mut peers = self.peers.lock().unwrap();
        for peer in peers.values_mut() {
            if peer.info.node_id == peer_id {
                peer.info.reputation = (peer.info.reputation - amount).max(0.0);

                // 평판이 너무 낮으면 연결 차단
                if peer.info.reputation < 1.0 {
                    peer.connection_state = ConnectionState::Banned;
                    let mut security = self.security_monitor.lock().unwrap();
                    security.blacklisted_peers.insert(peer_id.to_string());
                }
                break;
            }
        }
    }

    pub async fn broadcast_message(&self, message: P2PMessage) {
        let peers = self.peers.lock().unwrap().clone();

        for (addr, peer) in peers {
            if matches!(peer.connection_state, ConnectionState::Connected) &&
                peer.info.reputation >= 3.0 {
                // 실제 구현에서는 네트워크를 통해 메시지 전송
                println!("메시지 전송 -> {}: {:?}", addr, message);
            }
        }
    }

    pub fn get_network_stats(&self) -> NetworkStats {
        let peers = self.peers.lock().unwrap();
        let security = self.security_monitor.lock().unwrap();
        let chain = self.chain.lock().unwrap();

        let total_nodes = peers.len();
        let active_miners = peers.values()
            .filter(|p| p.info.services.contains(&Service::MiningPool))
            .count();

        let recent_alerts = security.security_alerts.iter()
            .filter(|alert| current_timestamp() - alert.timestamp < 86400)
            .count();

        NetworkStats {
            total_nodes,
            active_miners,
            network_hashrate: 0.0, // 실제 구현에서 계산
            avg_block_time: 600.0,  // 실제 구현에서 계산
            chain_height: chain.height() as u64,
            total_chainwork: chain.calculate_chainwork(),
            security_alerts_24h: recent_alerts,
        }
    }
}

impl NetworkSecurityMonitor {
    pub fn new() -> Self {
        NetworkSecurityMonitor {
            security_alerts: Vec::new(),
            suspicious_peers: HashSet::new(),
            blacklisted_peers: HashSet::new(),
            checkpoint_votes: HashMap::new(),
            attack_detection: AttackDetection::default(),
        }
    }
}

impl MessageCache {
    pub fn new() -> Self {
        MessageCache {
            seen_messages: HashMap::new(),
            block_announcements: HashMap::new(),
            cleanup_interval: 3600, // 1시간마다 정리
            last_cleanup: current_timestamp(),
        }
    }

    pub fn cleanup_old_messages(&mut self, now: u64) {
        let cutoff = now - 7200; // 2시간 이전 메시지 제거

        self.seen_messages.retain(|_, &mut timestamp| timestamp > cutoff);
        self.block_announcements.retain(|_, &mut timestamp| timestamp > cutoff);
    }
}

impl SybilDetection {
    pub fn check_similar_node(&mut self, node_id: &str, address: &str, timestamp: u64) {
        // IP 주소 패턴 검사
        let ip_prefix = address.split(':').next().unwrap_or("");
        let similar = self.similar_nodes.entry(ip_prefix.to_string())
            .or_insert_with(Vec::new);

        similar.push(node_id.to_string());

        // 같은 IP 대역에서 너무 많은 노드가 나타나면 의심
        if similar.len() > 5 {
            println!("⚠️ Sybil 공격 의심: IP {} 대역에서 {} 노드", ip_prefix, similar.len());
        }

        // 생성 시간 클러스터링
        for cluster in &mut self.creation_time_clusters {
            if let Some(first_time) = cluster.first().and_then(|id| {
                // 실제 구현에서는 노드 생성 시간을 추적
                Some(timestamp)
            }) {
                if timestamp.abs_diff(first_time) < 300 { // 5분 내
                    cluster.push(node_id.to_string());

                    if cluster.len() > 10 {
                        println!("⚠️ Sybil 공격 의심: 짧은 시간에 {} 노드 생성", cluster.len());
                    }
                    return;
                }
            }
        }

        // 새 클러스터 생성
        self.creation_time_clusters.push(vec![node_id.to_string()]);
    }
}

pub fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

// 브로드캐스트 함수
pub async fn broadcast(p2p: &P2PState, message: &P2PMessage) {
    p2p.broadcast_message(message.clone()).await;
}

// 서버 실행 함수 (간단한 버전)
pub async fn run_server(port: u16, p2p: P2PState) {
    println!("🌐 보안 강화 P2P 서버 시작: port {}", port);

    // 실제 구현에서는 tokio TCP 서버 등을 사용
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;

        // 주기적인 보안 체크
        p2p.security_monitor.lock().unwrap().security_alerts.retain(|alert| {
            current_timestamp() - alert.timestamp < 86400 * 7 // 7일간 보관
        });
    }
}