use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use hex;
use chrono::{Utc};
use crate::block::{Block};
use crate::tx::Tx;
use crate::blockchain::{Blockchain, SecurityConfig, CheckpointManager};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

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
    pub cpu_hashrate: Option<u64>,
    // 보안 강화 필드들
    pub mining_stats: MiningStats,
    pub security_monitor: SecurityMonitor,
    pub performance_tracker: PerformanceTracker,
}

#[derive(Debug, Clone, Default)]
pub struct MiningStats {
    pub total_hashes: u64,
    pub valid_blocks: u64,
    pub rejected_blocks: u64,
    pub average_time_per_block: f64,
    pub difficulty_adjustments: u64,
    pub last_block_time: u64,
    pub hashrate_samples: Vec<(u64, u64)>, // (timestamp, hashrate)
}

#[derive(Debug, Clone)]
pub struct SecurityMonitor {
    pub suspicious_activities: Vec<SuspiciousActivity>,
    pub difficulty_anomalies: Vec<DifficultyAnomaly>,
    pub timestamp_violations: u64,
    pub invalid_block_attempts: u64,
    pub security_score: f64,
    pub last_security_check: u64,
}

#[derive(Debug, Clone)]
pub struct SuspiciousActivity {
    pub activity_type: ActivityType,
    pub timestamp: u64,
    pub description: String,
    pub severity: Severity,
}

#[derive(Debug, Clone)]
pub enum ActivityType {
    TimestampManipulation,
    DifficultyBypass,
    InvalidNonce,
    SuspiciousHashPattern,
    RapidBlockGeneration,
}

#[derive(Debug, Clone)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone)]
pub struct DifficultyAnomaly {
    pub block_height: u64,
    pub expected_bits: u32,
    pub actual_bits: u32,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub struct PerformanceTracker {
    pub cpu_utilization: Vec<f64>,
    pub memory_usage: Vec<u64>,
    pub hash_efficiency: f64,
    pub optimal_difficulty: u32,
    pub benchmark_results: Vec<BenchmarkResult>,
    pub adaptive_settings: AdaptiveSettings,
}

#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub timestamp: u64,
    pub hashrate: u64,
    pub duration: u64,
    pub cpu_temp: Option<f64>,
    pub memory_used: u64,
}

#[derive(Debug, Clone)]
pub struct AdaptiveSettings {
    pub target_block_time: u64,
    pub difficulty_adjustment_threshold: f64,
    pub max_mining_duration: u64,
    pub auto_difficulty_enabled: bool,
    pub performance_monitoring: bool,
}

impl Default for SecurityMonitor {
    fn default() -> Self {
        SecurityMonitor {
            suspicious_activities: Vec::new(),
            difficulty_anomalies: Vec::new(),
            timestamp_violations: 0,
            invalid_block_attempts: 0,
            security_score: 10.0,
            last_security_check: Utc::now().timestamp() as u64,
        }
    }
}

impl Default for PerformanceTracker {
    fn default() -> Self {
        PerformanceTracker {
            cpu_utilization: Vec::new(),
            memory_usage: Vec::new(),
            hash_efficiency: 0.0,
            optimal_difficulty: Blockchain::MIN_BITS,
            benchmark_results: Vec::new(),
            adaptive_settings: AdaptiveSettings {
                target_block_time: 600, // 10분
                difficulty_adjustment_threshold: 0.1,
                max_mining_duration: 3600, // 1시간
                auto_difficulty_enabled: true,
                performance_monitoring: true,
            },
        }
    }
}

impl MinerState {
    pub fn new(address: String, target_bits: u32, mode: NodeMode) -> Self {
        let mut chain = Blockchain::new();

        // 보안 설정 강화
        chain.security_config = SecurityConfig {
            max_reorg_depth: 100,
            timestamp_tolerance: 60, // 1분으로 더 엄격하게
            difficulty_change_limit: 1,
            min_peer_agreement: 0.75, // 75% 합의
            enable_quantum_resistance: false,
            max_future_time: 60,
            min_block_interval: 1,
        };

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
            chain,
            is_mining: false,
            cpu_hashrate: None,
            mining_stats: MiningStats::default(),
            security_monitor: SecurityMonitor::default(),
            performance_tracker: PerformanceTracker::default(),
        }
    }

    /// 강화된 CPU 성능 벤치마킹
    pub fn comprehensive_calibration(&mut self, target_minutes: u64) {
        println!("🔬 포괄적 CPU 성능 분석 시작...");

        // 1. 기본 해시레이트 측정
        let basic_hashrate = self.benchmark_basic_hashing(5);

        // 2. 메모리 하드 해싱 벤치마크
        let memory_hard_hashrate = self.benchmark_memory_hard_hashing(5);

        // 3. CPU 온도 및 안정성 테스트
        let stability_result = self.benchmark_stability(10);

        // 4. 최적 설정 계산
        self.cpu_hashrate = Some(basic_hashrate);
        self.calculate_optimal_settings(target_minutes, basic_hashrate, memory_hard_hashrate);

        // 벤치마크 결과 저장
        let benchmark = BenchmarkResult {
            timestamp: Utc::now().timestamp() as u64,
            hashrate: basic_hashrate,
            duration: 20,
            cpu_temp: None, // 실제 구현시 CPU 온도 측정
            memory_used: 0,  // 실제 구현시 메모리 사용량 측정
        };

        self.performance_tracker.benchmark_results.push(benchmark);

        println!("⚡ 기본 해시레이트: {} H/s", basic_hashrate);
        println!("💾 메모리 하드 해시레이트: {} H/s", memory_hard_hashrate);
        println!("🎯 최적 난이도: {} (예상 시간: {:.1}분)",
                 self.target_bits,
                 (2_u64.pow(self.target_bits) as f64 / basic_hashrate as f64) / 60.0);

        if !stability_result {
            println!("⚠️ 안정성 테스트 실패 - 보수적 설정 적용");
            self.apply_conservative_settings();
        }
    }

    fn benchmark_basic_hashing(&self, seconds: u64) -> u64 {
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

    fn benchmark_memory_hard_hashing(&self, seconds: u64) -> u64 {
        let deadline = Instant::now() + Duration::from_secs(seconds);
        let mut nonce: u64 = 0;
        let mut count: u64 = 0;

        // 더미 블록 헤더 생성
        let dummy_header = crate::block::BlockHeader {
            version: 1,
            index: 0,
            prev_hash: "test".to_string(),
            merkle_root: "test".to_string(),
            timestamp: Utc::now().timestamp() as u64,
            bits: 16,
            nonce: 0,
            mix_hash: String::new(),
        };

        while Instant::now() < deadline {
            let mut header = dummy_header.clone();
            header.nonce = nonce;
            let _ = Block::calculate_hash(&header);
            nonce = nonce.wrapping_add(1);
            count = count.wrapping_add(1);
        }

        count / seconds
    }

    fn benchmark_stability(&self, seconds: u64) -> bool {
        // 안정성 테스트 - 지속적인 해싱으로 시스템 안정성 확인
        let start = Instant::now();
        let mut last_check = start;
        let mut samples = Vec::new();

        while start.elapsed().as_secs() < seconds {
            let sample_start = Instant::now();
            let hashrate = self.benchmark_basic_hashing(1);
            samples.push(hashrate);

            // 1초마다 체크
            if last_check.elapsed().as_secs() >= 1 {
                last_check = Instant::now();
            }
        }

        // 안정성 분석
        if samples.len() < 5 {
            return false;
        }

        let avg = samples.iter().sum::<u64>() as f64 / samples.len() as f64;
        let variance = samples.iter()
            .map(|&x| (x as f64 - avg).powi(2))
            .sum::<f64>() / samples.len() as f64;

        let coefficient_of_variation = variance.sqrt() / avg;

        // 변동계수가 30% 미만이면 안정적으로 판정
        coefficient_of_variation < 0.3
    }

    fn calculate_optimal_settings(&mut self, target_minutes: u64, basic_rate: u64, _memory_rate: u64) {
        let target_seconds = target_minutes * 60;
        let expected_tries = (basic_rate as f64) * (target_seconds as f64);

        let mut bits = expected_tries.max(1.0).log2().floor() as u32;
        bits = bits.saturating_add(1); // 약간의 여유
        bits = bits.clamp(Blockchain::MIN_BITS, Blockchain::MAX_BITS);

        self.target_bits = bits;
        self.performance_tracker.optimal_difficulty = bits;

        // 적응적 설정 업데이트
        self.performance_tracker.adaptive_settings.target_block_time = target_seconds;
    }

    fn apply_conservative_settings(&mut self) {
        // 안정성이 떨어질 때 보수적 설정 적용
        if self.target_bits > Blockchain::MIN_BITS + 2 {
            self.target_bits -= 2;
        }

        self.performance_tracker.adaptive_settings.auto_difficulty_enabled = false;
        self.performance_tracker.adaptive_settings.max_mining_duration = 1800; // 30분으로 제한
    }

    /// 보안 모니터링이 통합된 채굴 함수
    pub fn mine_with_security_monitoring(
        &mut self,
        epoch: u64,
        prev_hash: &str,
        index: u64,
        reward: u64,
    ) -> Option<Block> {
        // 채굴 시작 전 보안 체크
        if !self.pre_mining_security_check() {
            println!("❌ 보안 체크 실패 - 채굴 중단");
            return None;
        }

        self.start_mining();
        let mining_start = Instant::now();

        let reward_tx = Tx {
            from: "network".to_string(),
            to: self.address.clone(),
            amount: reward,
            note: format!("Block reward at epoch {}", epoch),
            timestamp: Utc::now().timestamp() as u64,
            signature: None,
        };

        let txs = vec![reward_tx];
        let bits = self.chain.calculate_difficulty();

        // 난이도 이상 감지
        if let Some(anomaly) = self.detect_difficulty_anomaly(bits, index) {
            self.security_monitor.difficulty_anomalies.push(anomaly);
        }

        let candidate_block = Block::new(index, prev_hash.to_string(), txs, bits);

        let mut nonce: u64 = 0;
        let max_tries = self.calculate_max_tries();
        let mut last_stats_update = Instant::now();
        let mut last_hashrate_update = Instant::now();
        let mut hashes_in_interval: u64 = 0;
        loop {
            // 채굴 중단 체크
            if !self.is_mining {
                return None;
            }
            self.tries += 1;
            self.mining_stats.total_hashes += 1;
            hashes_in_interval += 1;

            // 🔥 해시레이트 주기적으로 업데이트
            if last_hashrate_update.elapsed().as_secs() >= 1 {
                let elapsed_secs = last_hashrate_update.elapsed().as_secs();
                if elapsed_secs > 0 {
                    let hashrate = hashes_in_interval / elapsed_secs;
                    self.cpu_hashrate = Some(hashrate);
                }
                hashes_in_interval = 0;
                last_hashrate_update = Instant::now();
            }
            // 최대 채굴 시간 체크
            if mining_start.elapsed().as_secs() > self.performance_tracker.adaptive_settings.max_mining_duration {
                println!("⏰ 최대 채굴 시간 초과 - 중단");
                self.stop_mining();
                return None;
            }

            self.tries += 1;
            self.mining_stats.total_hashes += 1;

            let mut temp_header = candidate_block.header.clone();
            temp_header.nonce = nonce;

            // 타임스탬프 검증
            if !self.validate_mining_timestamp(&temp_header) {
                self.record_suspicious_activity(
                    ActivityType::TimestampManipulation,
                    "Invalid timestamp during mining".to_string(),
                    Severity::Medium
                );
                nonce = nonce.wrapping_add(1);
                continue;
            }

            let hash = Block::calculate_hash(&temp_header);
            self.last_hash = hash.clone();

            // 해시 패턴 검증
            if self.detect_suspicious_hash_pattern(&hash) {
                self.record_suspicious_activity(
                    ActivityType::SuspiciousHashPattern,
                    format!("Suspicious hash pattern: {}", hash),
                    Severity::High
                );
            }

            if let Ok(hash_bytes) = hex::decode(&hash) {
                if meets_target_strict(&hash_bytes, bits) {
                    // 이중 검증
                    if self.validate_mined_block(&candidate_block, nonce, &hash) {
                        self.mined_blocks += 1;
                        self.solved += 1;
                        self.mining_stats.valid_blocks += 1;

                        // 성능 통계 업데이트
                        let mining_time = mining_start.elapsed().as_secs_f64();
                        self.mining_stats.average_time_per_block =
                            (self.mining_stats.average_time_per_block * (self.solved - 1) as f64 + mining_time)
                                / self.solved as f64;

                        let final_block = candidate_block.finalize_with_nonce(nonce);
                        self.stop_mining();

                        println!("✅ 블록 채굴 완료: {} 시도, {:.1}초 소요", self.tries, mining_time);
                        return Some(final_block);
                    } else {
                        // 검증 실패한 블록
                        self.mining_stats.rejected_blocks += 1;
                        self.security_monitor.invalid_block_attempts += 1;

                        self.record_suspicious_activity(
                            ActivityType::InvalidNonce,
                            "Block validation failed after meeting target".to_string(),
                            Severity::High
                        );
                    }
                }
            }

            // 주기적 통계 업데이트
            if last_stats_update.elapsed().as_secs() >= 10 {
                self.update_mining_stats();
                last_stats_update = Instant::now();
            }

            nonce = nonce.wrapping_add(1);

            if nonce > max_tries {
                println!("⏱️ 최대 시도 횟수 도달 - 채굴 종료");
                self.stop_mining();
                return None;
            }
        }
    }

    fn pre_mining_security_check(&mut self) -> bool {
        let now = Utc::now().timestamp() as u64;

        // 1. 보안 점수 확인
        if self.security_monitor.security_score < 5.0 {
            println!("❌ 보안 점수 너무 낮음: {}", self.security_monitor.security_score);
            return false;
        }

        // 2. 최근 의심스러운 활동 체크
        let recent_activities = self.security_monitor.suspicious_activities.iter()
            .filter(|activity| now - activity.timestamp < 3600) // 1시간 내
            .count();

        if recent_activities > 10 {
            println!("❌ 최근 의심스러운 활동이 너무 많음: {}", recent_activities);
            return false;
        }

        // 3. 체인 상태 검증
        if !self.validate_chain_integrity() {
            return false;
        }

        true
    }

    fn detect_difficulty_anomaly(&self, actual_bits: u32, block_height: u64) -> Option<DifficultyAnomaly> {
        let expected_bits = self.chain.calculate_difficulty();

        if actual_bits != expected_bits {
            Some(DifficultyAnomaly {
                block_height,
                expected_bits,
                actual_bits,
                timestamp: Utc::now().timestamp() as u64,
            })
        } else {
            None
        }
    }

    fn calculate_max_tries(&self) -> u64 {
        if let Some(hashrate) = self.cpu_hashrate {
            hashrate * self.performance_tracker.adaptive_settings.max_mining_duration
        } else {
            10_000_000 // 기본값
        }
    }

    fn validate_mining_timestamp(&mut self, header: &crate::block::BlockHeader) -> bool {
        let now = Utc::now().timestamp() as u64;

        // 미래 시간 체크 (1분 허용)
        if header.timestamp > now + 60 {
            self.security_monitor.timestamp_violations += 1;
            return false;
        }

        // 과거 시간 체크
        if let Some(last_block) = self.chain.chain.last() {
            if header.timestamp <= last_block.timestamp {
                self.security_monitor.timestamp_violations += 1;
                return false;
            }
        }

        true
    }

    fn detect_suspicious_hash_pattern(&self, hash: &str) -> bool {
        // 의심스러운 해시 패턴 감지

        // 1. 너무 많은 연속된 0 또는 F
        let consecutive_zeros = hash.chars()
            .collect::<Vec<_>>()
            .windows(8)
            .any(|window| window.iter().all(|&c| c == '0'));

        let consecutive_fs = hash.chars()
            .collect::<Vec<_>>()
            .windows(8)
            .any(|window| window.iter().all(|&c| c == 'f' || c == 'F'));

        // 2. 반복 패턴 감지
        let has_repeat_pattern = hash.len() >= 16 &&
            hash[0..8] == hash[8..16];

        consecutive_zeros || consecutive_fs || has_repeat_pattern
    }

    fn validate_mined_block(&self, block: &Block, nonce: u64, hash: &str) -> bool {
        // 이중 검증
        let mut temp_header = block.header.clone();
        temp_header.nonce = nonce;

        let recalculated_hash = Block::calculate_hash(&temp_header);

        if recalculated_hash != *hash {
            println!("❌ 해시 재계산 불일치");
            return false;
        }

        // 타임스탬프 재검증
        if !self.chain.validate_timestamp_strict(&Block {
            index: block.index,
            timestamp: block.timestamp,
            prev_hash: block.prev_hash.clone(),
            hash: hash.to_string(),
            txs: block.txs.clone(),
            header: temp_header,
        }) {
            println!("❌ 타임스탬프 재검증 실패");
            return false;
        }

        true
    }

    fn update_mining_stats(&mut self) {
        let now = Utc::now().timestamp() as u64;

        // 해시레이트 샘플 추가
        if let Some(hashrate) = self.cpu_hashrate {
            self.mining_stats.hashrate_samples.push((now, hashrate));

            // 오래된 샘플 제거 (24시간)
            self.mining_stats.hashrate_samples.retain(|(timestamp, _)| {
                now - timestamp < 86400
            });
        }

        // 보안 점수 업데이트
        self.update_security_score();
    }

    fn update_security_score(&mut self) {
        let mut score = 10.0;

        // 의심스러운 활동에 따른 점수 감소
        let recent_high_severity = self.security_monitor.suspicious_activities.iter()
            .filter(|activity| {
                let age = Utc::now().timestamp() as u64 - activity.timestamp;
                age < 3600 && matches!(activity.severity, Severity::High | Severity::Critical)
            })
            .count();

        score -= recent_high_severity as f64 * 2.0;

        // 타임스탬프 위반에 따른 점수 감소
        if self.security_monitor.timestamp_violations > 10 {
            score -= (self.security_monitor.timestamp_violations as f64 / 10.0).min(3.0);
        }

        // 무효 블록 시도에 따른 점수 감소
        if self.security_monitor.invalid_block_attempts > 5 {
            score -= (self.security_monitor.invalid_block_attempts as f64 / 5.0).min(2.0);
        }

        self.security_monitor.security_score = score.max(0.0);
    }

    fn record_suspicious_activity(&mut self, activity_type: ActivityType, description: String, severity: Severity) {
        let activity = SuspiciousActivity {
            activity_type,
            timestamp: Utc::now().timestamp() as u64,
            description,
            severity,
        };

        self.security_monitor.suspicious_activities.push(activity);

        // 오래된 활동 제거 (7일)
        let cutoff = Utc::now().timestamp() as u64 - (7 * 24 * 3600);
        self.security_monitor.suspicious_activities.retain(|activity| activity.timestamp > cutoff);

        // 보안 점수 즉시 업데이트
        self.update_security_score();
    }

    fn validate_chain_integrity(&self) -> bool {
        if self.chain.chain.len() < 2 {
            return true;
        }

        // 최근 10개 블록만 검증 (성능 고려)
        let start_idx = self.chain.chain.len().saturating_sub(10);

        for i in (start_idx + 1)..self.chain.chain.len() {
            let current = &self.chain.chain[i];
            let prev = &self.chain.chain[i - 1];

            // 기본 연결성 체크
            if current.prev_hash != prev.hash {
                println!("❌ 체인 무결성 실패: 블록 {}", current.index);
                return false;
            }

            // 타임스탬프 순서 체크
            if current.timestamp <= prev.timestamp {
                println!("❌ 타임스탬프 순서 오류: 블록 {}", current.index);
                return false;
            }
        }

        true
    }

    /// 적응적 난이도 조정
    pub fn adaptive_difficulty_adjustment(&mut self) {
        if !self.performance_tracker.adaptive_settings.auto_difficulty_enabled {
            return;
        }

        if self.solved < 3 {
            return; // 충분한 데이터가 없음
        }

        let current_avg_time = self.mining_stats.average_time_per_block;
        let target_time = self.performance_tracker.adaptive_settings.target_block_time as f64;
        let threshold = self.performance_tracker.adaptive_settings.difficulty_adjustment_threshold;

        let ratio = current_avg_time / target_time;

        if ratio < (1.0 - threshold) && self.target_bits < Blockchain::MAX_BITS {
            // 너무 빠름 - 난이도 증가
            self.target_bits += 1;
            self.mining_stats.difficulty_adjustments += 1;
            println!("⬆️ 적응적 난이도 증가: {} (평균 시간: {:.1}초)",
                     self.target_bits, current_avg_time);
        } else if ratio > (1.0 + threshold) && self.target_bits > Blockchain::MIN_BITS {
            // 너무 느림 - 난이도 감소
            self.target_bits -= 1;
            self.mining_stats.difficulty_adjustments += 1;
            println!("⬇️ 적응적 난이도 감소: {} (평균 시간: {:.1}초)",
                     self.target_bits, current_avg_time);
        }
    }

    /// 성능 최적화 제안
    pub fn get_performance_recommendations(&self) -> Vec<String> {
        let mut recommendations = Vec::new();

        // 해시레이트 기반 권장사항
        if let Some(hashrate) = self.cpu_hashrate {
            if hashrate < 1000 {
                recommendations.push("💡 CPU 성능이 낮습니다. 더 강력한 하드웨어를 고려하세요.".to_string());
            }

            if hashrate > 100000 {
                recommendations.push("💡 높은 성능입니다. 난이도를 높여 더 안정적인 채굴을 시도하세요.".to_string());
            }
        }

        // 성공률 기반 권장사항
        if self.tries > 0 {
            let success_rate = (self.solved as f64 / self.tries as f64) * 100.0;

            if success_rate < 0.001 {
                recommendations.push("💡 성공률이 낮습니다. 난이도를 낮추는 것을 고려하세요.".to_string());
            }

            if success_rate > 0.1 {
                recommendations.push("💡 성공률이 높습니다. 난이도를 높여 더 도전적인 채굴을 시도하세요.".to_string());
            }
        }

        // 보안 점수 기반 권장사항
        if self.security_monitor.security_score < 7.0 {
            recommendations.push("🔒 보안 점수가 낮습니다. 의심스러운 활동을 검토하고 시스템을 점검하세요.".to_string());
        }

        // 평균 블록 시간 기반 권장사항
        let target_time = self.performance_tracker.adaptive_settings.target_block_time as f64;
        if self.mining_stats.average_time_per_block > target_time * 2.0 {
            recommendations.push("⏰ 평균 블록 시간이 목표보다 깁니다. 난이도 조정을 고려하세요.".to_string());
        }

        if recommendations.is_empty() {
            recommendations.push("✅ 현재 설정이 최적 상태입니다.".to_string());
        }

        recommendations
    }

    /// 보안 리포트 생성
    pub fn generate_security_report(&self) -> String {
        let mut report = String::new();

        report.push_str("🔒 보안 리포트\n");
        report.push_str("================\n\n");

        // 전체 보안 점수
        report.push_str(&format!("🎯 전체 보안 점수: {:.1}/10.0\n\n", self.security_monitor.security_score));

        // 의심스러운 활동
        if !self.security_monitor.suspicious_activities.is_empty() {
            report.push_str("⚠️ 최근 의심스러운 활동:\n");
            let recent_activities: Vec<_> = self.security_monitor.suspicious_activities.iter()
                .rev()
                .take(5)
                .collect();

            for activity in recent_activities {
                let severity_icon = match activity.severity {
                    Severity::Low => "🟡",
                    Severity::Medium => "🟠",
                    Severity::High => "🔴",
                    Severity::Critical => "💀",
                };

                report.push_str(&format!("  {} {:?}: {}\n",
                                         severity_icon, activity.activity_type, activity.description));
            }
            report.push_str("\n");
        }

        // 난이도 이상
        if !self.security_monitor.difficulty_anomalies.is_empty() {
            report.push_str("📊 난이도 이상 감지:\n");
            let recent_anomalies: Vec<_> = self.security_monitor.difficulty_anomalies.iter()
                .rev()
                .take(3)
                .collect();

            for anomaly in recent_anomalies {
                report.push_str(&format!("  블록 {}: 예상 {} → 실제 {}\n",
                                         anomaly.block_height, anomaly.expected_bits, anomaly.actual_bits));
            }
            report.push_str("\n");
        }

        // 통계 요약
        report.push_str("📈 보안 통계:\n");
        report.push_str(&format!("  타임스탬프 위반: {}\n", self.security_monitor.timestamp_violations));
        report.push_str(&format!("  무효 블록 시도: {}\n", self.security_monitor.invalid_block_attempts));
        report.push_str(&format!("  총 의심 활동: {}\n", self.security_monitor.suspicious_activities.len()));

        report
    }

    // 기존 메서드들 유지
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

    /// 호환성을 위한 기본 채굴 함수
    pub fn mine(
        &mut self,
        epoch: u64,
        prev_hash: &str,
        index: u64,
        reward: u64,
    ) -> Option<Block> {
        // 보안 강화 버전으로 리다이렉트
        self.mine_with_security_monitoring(epoch, prev_hash, index, reward)
    }
}

/// 강화된 타겟 검증 함수
pub fn meets_target_strict(digest: &[u8], bits: u32) -> bool {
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

/// 고급 CPU 해시레이트 벤치마킹
pub fn advanced_benchmark_hashrate(seconds: u64, difficulty_bits: u32) -> (u64, f64) {
    let seconds = seconds.max(1);
    let deadline = Instant::now() + Duration::from_secs(seconds);

    let mut nonce: u64 = 0;
    let mut hash_count: u64 = 0;
    let mut target_hits: u64 = 0;

    // 더미 헤더 생성
    let dummy_header = crate::block::BlockHeader {
        version: 1,
        index: 0,
        prev_hash: "benchmark".to_string(),
        merkle_root: "benchmark".to_string(),
        timestamp: Utc::now().timestamp() as u64,
        bits: difficulty_bits,
        nonce: 0,
        mix_hash: String::new(),
    };

    while Instant::now() < deadline {
        let mut header = dummy_header.clone();
        header.nonce = nonce;

        let hash = Block::calculate_hash(&header);
        hash_count += 1;

        if let Ok(hash_bytes) = hex::decode(&hash) {
            if meets_target_strict(&hash_bytes, difficulty_bits) {
                target_hits += 1;
            }
        }

        nonce = nonce.wrapping_add(1);
    }

    let hashrate = hash_count / seconds;
    let target_hit_rate = target_hits as f64 / hash_count as f64;

    (hashrate, target_hit_rate)
}

/// 초기화된 마이너 생성 (보안 강화 버전)
pub fn initialize_secure_miner_with_benchmark(
    address: String,
    mode: NodeMode,
    target_minutes: u64
) -> MinerState {
    let mut miner = MinerState::new(address, Blockchain::MIN_BITS, mode);

    // 포괄적 벤치마킹 및 보안 설정
    miner.comprehensive_calibration(target_minutes);

    println!("🛡️ 보안 강화 마이너 초기화 완료");
    println!("   보안 점수: {:.1}/10", miner.security_monitor.security_score);
    println!("   적응적 난이도 조정: {}",
             if miner.performance_tracker.adaptive_settings.auto_difficulty_enabled { "활성화" } else { "비활성화" });

    miner
}