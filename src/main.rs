mod miner;
mod state;
mod ui;
mod block;
mod p2p;
mod storage;
mod wallet;
mod api;
mod pow;
mod blockchain;
mod tx;

use std::error::Error;
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use tui::{backend::CrosstermBackend, Terminal};
use chrono::Utc;
use tokio::runtime::Runtime;

use ui::draw_ui;
use p2p::{run_server, broadcast, P2PMessage, P2PState};
use std::env;
use crate::blockchain::Blockchain;
use crate::miner::{MinerState, NodeMode, initialize_secure_miner_with_benchmark};
use crate::wallet::Wallet;

fn parse_mode(arg: &str, keep: usize) -> NodeMode {
    match arg.to_lowercase().as_str() {
        "full" => NodeMode::Full,
        "pruned" => NodeMode::Pruned { keep },
        "light" => NodeMode::Light,
        _ => NodeMode::Full,
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // 명령줄 인수 파싱
    let args: Vec<String> = env::args().collect();
    let port: u16 = args.get(1).unwrap_or(&"6000".to_string())
        .parse()
        .expect("포트는 숫자여야 합니다");
    let mode_str = args.get(2).map(String::as_str).unwrap_or("full");
    let data_dir = args.get(3).map(String::as_str).unwrap_or("./data");
    let keep: usize = args.get(4).unwrap_or(&"200".to_string()).parse().unwrap_or(200);
    let target_minutes: u64 = args.get(5).unwrap_or(&"10".to_string()).parse().unwrap_or(10);

    let mode = parse_mode(mode_str, keep);

    println!("🔒 보안 강화 Corea Node 시작");
    println!("=====================================");

    // 새로운 지갑 생성
    let wallet = Wallet::new();
    println!("🔑 새 지갑 생성됨!");
    println!("   주소: {}", wallet.address());
    println!("   공개키: {:?}", wallet.public);

    // 주의: 실제 배포에서는 개인키를 로그에 출력하지 말 것!
    if cfg!(debug_assertions) {
        println!("   개인키: {:?}", wallet.secret);
    }

    let addr = wallet.address();
    println!("🚀 Corea Node 시작: 127.0.0.1:{} | 주소={}", port, addr);

    // 보안 강화 마이너 초기화 (포괄적 벤치마킹 포함)
    println!("\n🔬 보안 강화 마이너 초기화 중...");
    let state = Arc::new(Mutex::new(
        initialize_secure_miner_with_benchmark(addr.clone(), mode, target_minutes)
    ));

    // 보안 강화 블록체인 로드
    let chain_ref = Arc::new(Mutex::new(
        Blockchain::load_or_init("./data/chain.json")
    ));

    // 보안 강화 P2P 상태 초기화
    let p2p = P2PState::new(chain_ref.clone(), state.clone());

    // 하드코딩된 체크포인트 추가 (보안 강화)
    {
        let mut chain = chain_ref.lock().unwrap();
        if chain.chain.len() > 1000 {
            let hash_1000 = chain.chain[1000].hash.clone(); // 값만 꺼내기
            chain.checkpoint_manager.add_hardcoded_checkpoint(1000, hash_1000);
        }
        if chain.chain.len() > 5000 {
            let hash_5000 = chain.chain[5000].hash.clone(); // 값만 꺼내기
            chain.checkpoint_manager.add_hardcoded_checkpoint(5000, hash_5000);
        }
    }

    // 피어 설정 (개발용)
    setup_development_peers(&p2p, port);

    // 보안 상태 출력
    print_security_status(&state);

    // 🔥 단일 Runtime 생성
    let rt = Runtime::new()?;

    // P2P 서버 시작 (보안 강화 버전)
    let p2p_for_server = p2p.clone();
    rt.spawn(async move {
        run_server(port, p2p_for_server).await;
    });

    // 보안 모니터링 태스크 시작
    let p2p_for_monitoring = p2p.clone();
    rt.spawn_blocking(move || {
        tokio::runtime::Handle::current().block_on(async {
            run_server(port, p2p_for_monitoring).await;
        });
    });

    // 백그라운드 채굴 태스크 시작 (보안 강화)
    let state_for_mining = state.clone();
    let chain_for_mining = chain_ref.clone();
    let p2p_for_mining = p2p.clone();

    rt.spawn(async move {
        secure_mining_loop(state_for_mining, chain_for_mining, p2p_for_mining).await;
    });

    // UI 설정
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // UI 메인 루프 (보안 강화)
    let result = secure_ui_loop(&mut terminal, state.clone());

    // 정리
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn setup_development_peers(p2p: &P2PState, port: u16) {
    // 개발 환경용 피어 설정
    match port {
        6000 => {
            p2p.add_peer("127.0.0.1:6001".to_string());
            println!("📡 개발 피어 추가: 127.0.0.1:6001");
        },
        6001 => {
            p2p.add_peer("127.0.0.1:6000".to_string());
            println!("📡 개발 피어 추가: 127.0.0.1:6000");
        },
        _ => {
            // 다른 포트의 경우 기본 부트스트랩 노드에 연결 시도
            p2p.add_peer("127.0.0.1:6000".to_string());
            p2p.add_peer("127.0.0.1:6001".to_string());
            println!("📡 기본 피어들에 연결 시도");
        }
    }
}

fn print_security_status(state: &Arc<Mutex<MinerState>>) {
    let st = state.lock().unwrap();

    println!("\n🛡️ 보안 상태 요약:");
    println!("=====================================");
    println!("보안 점수: {:.1}/10", st.security_monitor.security_score);
    println!("타임스탬프 위반: {}", st.security_monitor.timestamp_violations);
    println!("무효 블록 시도: {}", st.security_monitor.invalid_block_attempts);
    println!("의심스러운 활동: {} 건", st.security_monitor.suspicious_activities.len());

    if st.performance_tracker.adaptive_settings.auto_difficulty_enabled {
        println!("적응적 난이도 조정: ✅ 활성화");
    } else {
        println!("적응적 난이도 조정: ❌ 비활성화");
    }

    println!("최대 재구성 깊이: {} 블록", st.chain.security_config.max_reorg_depth);
    println!("체크포인트 수: {}", st.chain.checkpoint_manager.checkpoints.len());

    // 성능 권장사항 출력
    let recommendations = st.get_performance_recommendations();
    if !recommendations.is_empty() {
        println!("\n💡 권장사항:");
        for rec in recommendations {
            println!("   {}", rec);
        }
    }

    println!("=====================================\n");
}

/// 보안 모니터링 루프
async fn security_monitoring_loop(p2p: P2PState) {
    let mut last_security_check = Instant::now();
    let mut last_checkpoint_process = Instant::now();

    loop {
        tokio::time::sleep(Duration::from_secs(30)).await; // 30초마다 체크

        // 보안 체크 수행
        if last_security_check.elapsed() >= Duration::from_secs(300) { // 5분마다
            perform_security_checks(&p2p).await;
            last_security_check = Instant::now();
        }

        // 체크포인트 처리
        if last_checkpoint_process.elapsed() >= Duration::from_secs(600) { // 10분마다
            process_checkpoints(&p2p).await;
            last_checkpoint_process = Instant::now();
        }

        // 네트워크 상태 확인
        check_network_health(&p2p).await;
    }
}

async fn perform_security_checks(p2p: &P2PState) {
    let stats = p2p.get_network_stats();

    // 보안 알림이 많으면 경고
    if stats.security_alerts_24h > 10 {
        println!("⚠️ 24시간 내 보안 경고 {} 건 - 네트워크 상태 점검 필요", stats.security_alerts_24h);

        let alert_msg = P2PMessage::SecurityAlert {
            alert_type: p2p::SecurityAlertType::SybilAttack,
            description: format!("높은 보안 경고 빈도: {} 건/24h", stats.security_alerts_24h),
            severity: p2p::AlertSeverity::Warning,
            reporter_id: p2p.node_id.clone(),
            timestamp: p2p::current_timestamp(),
            affected_blocks: vec![],
        };

        broadcast(p2p, &alert_msg).await;
    }

    // 피어 평판 정리
    {
        let mut peers = p2p.peers.lock().unwrap();
        let mut removed_peers = Vec::new();

        for (addr, peer) in peers.iter() {
            if peer.info.reputation < 1.0 {
                removed_peers.push(addr.clone());
            }
        }

        for addr in removed_peers {
            peers.remove(&addr);
            println!("🚫 낮은 평판 피어 제거: {}", addr);
        }
    }
}

async fn process_checkpoints(p2p: &P2PState) {
    let mut chain = p2p.chain.lock().unwrap();
    chain.checkpoint_manager.process_pending_checkpoints();

    // 자동 체크포인트 제안
    let current_height = chain.height() as u64;
    if chain.checkpoint_manager.should_create_checkpoint(current_height) {
        let last_block = chain.chain.last().unwrap();

        let checkpoint_msg = P2PMessage::CheckpointProposal {
            height: current_height,
            hash: last_block.hash.clone(),
            proposer_id: p2p.node_id.clone(),
            signatures: vec![],
        };

        broadcast(p2p, &checkpoint_msg).await;
        println!("📍 체크포인트 제안: height {}", current_height);
    }
}

async fn check_network_health(p2p: &P2PState) {
    let peers = p2p.peers.lock().unwrap();
    let connected_peers = peers.values()
        .filter(|p| matches!(p.connection_state, p2p::ConnectionState::Connected))
        .count();

    if connected_peers < 2 {
        println!("⚠️ 연결된 피어 부족: {} 개", connected_peers);
    }

    // 네트워크 분할 감지
    let now = p2p::current_timestamp();
    let recent_messages = peers.values()
        .filter(|p| now - p.last_message < 300) // 5분 내 메시지
        .count();

    if connected_peers > 5 && recent_messages < connected_peers / 2 {
        println!("⚠️ 네트워크 분할 가능성 감지");
    }
}

/// 보안 강화 채굴 루프
async fn secure_mining_loop(
    state: Arc<Mutex<MinerState>>,
    chain: Arc<Mutex<Blockchain>>,
    p2p: P2PState,
) {
    let mut last_difficulty_adjustment = Instant::now();
    let mut mining_session_start = Instant::now();

    loop {
        let epoch = Utc::now().timestamp() as u64 / 900;

        // 체인 동기화 (보안 강화)
        {
            let mut st = state.lock().unwrap();
            let mut chain_guard = chain.lock().unwrap();

            if chain_guard.is_stronger_than(&st.chain) {
                // 더 강한 체인으로 교체하기 전 보안 검증
                if st.chain.validate_against_attacks(&chain_guard) {
                    st.chain = chain_guard.clone();
                    // println!("🔄 보안 검증 후 체인 동기화 완료");
                } else {
                    // println!("❌ 체인 동기화 실패: 보안 검증 실패");
                }
            } else if st.chain.is_stronger_than(&chain_guard) {
                *chain_guard = st.chain.clone();
            }
        }

        // 채굴 파라미터 준비
        let (prev_hash, index, should_mine) = {
            let st = state.lock().unwrap();
            let should_mine = st.is_mining && st.security_monitor.security_score >= 5.0;
            (st.chain.last_hash(), st.chain.chain.len() as u64, should_mine)
        };

        if should_mine {
            // 보안 강화 채굴 수행
            if let Ok(mined_result) = tokio::task::spawn_blocking({
                let state_clone = state.clone();
                move || {
                    let mut st = state_clone.lock().unwrap();
                    st.mine_with_security_monitoring(epoch, &prev_hash, index, 100)
                }
            }).await {
                if let Some(block) = mined_result {
                    // 채굴 성공 시 보안 검증 및 처리
                    let mut st = state.lock().unwrap();
                    let mut chain_guard = chain.lock().unwrap();

                    // 이중 검증 수행
                    if chain_guard.add_validated_block(block.clone(), "./data/chain.json") {
                        st.solved += 1;
                        st.last_hash = block.hash[..16].to_string();
                        st.mining_stats.last_block_time = p2p::current_timestamp();

                        println!("✅ 보안 검증된 블록 채굴 완료: #{} (난이도: {})",
                                 index, block.header.bits);

                        *chain_guard = st.chain.clone();
                        let _ = crate::storage::save_chain("./data/chain.json", &chain_guard);

                        // 보안 정보가 포함된 브로드캐스트
                        let msg = P2PMessage::NewBlock {
                            block: block.clone(),
                            chainwork: chain_guard.calculate_chainwork(),
                            height: index,
                            timestamp_median: chain_guard.get_median_time_past(),
                            sender_reputation: 10.0, // 자체 채굴한 블록이므로 최대 평판
                        };

                        let p2p_clone = p2p.clone();
                        tokio::spawn(async move {
                            broadcast(&p2p_clone, &msg).await;
                        });

                        // 체크포인트 자동 생성 고려
                        if chain_guard.checkpoint_manager.should_create_checkpoint(index) {
                            let checkpoint_msg = P2PMessage::CheckpointProposal {
                                height: index,
                                hash: block.hash.clone(),
                                proposer_id: p2p.node_id.clone(),
                                signatures: vec![],
                            };

                            let p2p_clone = p2p.clone();
                            tokio::spawn(async move {
                                broadcast(&p2p_clone, &checkpoint_msg).await;
                            });
                        }
                    } else {
                        st.mining_stats.rejected_blocks += 1;
                        println!("❌ 채굴된 블록 검증 실패");
                    }
                }
            }
        }

        // 적응적 난이도 조정
        if last_difficulty_adjustment.elapsed() >= Duration::from_secs(600) { // 10분마다
            let mut st = state.lock().unwrap();
            st.adaptive_difficulty_adjustment();
            last_difficulty_adjustment = Instant::now();
        }

        // 채굴 세션 시간 초과 체크
        if mining_session_start.elapsed() >= Duration::from_secs(3600) { // 1시간
            let mut st = state.lock().unwrap();
            if st.mining_stats.valid_blocks == 0 {
                println!("⏰ 1시간 동안 블록 채굴 실패 - 난이도 조정 고려");
                if st.target_bits > blockchain::Blockchain::MIN_BITS {
                    st.target_bits -= 1;
                    println!("⬇️ 자동 난이도 감소: {}", st.target_bits);
                }
            }
            mining_session_start = Instant::now();
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 보안 강화 UI 루프
fn secure_ui_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    state: Arc<Mutex<MinerState>>,
) -> Result<(), Box<dyn Error>> {
    let mut last_update = Instant::now();
    let mut last_security_report = Instant::now();
    const UI_UPDATE_INTERVAL: Duration = Duration::from_millis(150);

    loop {
        let now = Instant::now();

        // UI 업데이트 (애니메이션을 위해)
        if now.duration_since(last_update) >= UI_UPDATE_INTERVAL {
            let st = state.lock().unwrap();
            terminal.draw(|f| draw_ui(f, &st))?;
            drop(st);
            last_update = now;
        }

        // 보안 리포트 주기적 출력 (5분마다)
        if now.duration_since(last_security_report) >= Duration::from_secs(300) {
            let st = state.lock().unwrap();
            if st.security_monitor.security_score < 8.0 {
                println!("\n{}", st.generate_security_report());
            }
            drop(st);
            last_security_report = now;
        }

        // 키 입력 처리 (확장된 기능)
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => {
                        println!("안전한 종료 중...");
                        break;
                    },
                    KeyCode::Char('m') => {
                        // 채굴 토글
                        let mut st = state.lock().unwrap();
                        st.is_mining = !st.is_mining;
                        println!("채굴 상태: {}", if st.is_mining { "시작" } else { "중지" });
                    },
                    KeyCode::Char('r') => {
                        // 통계 리셋
                        let mut st = state.lock().unwrap();
                        st.tries = 0;
                        st.solved = 0;
                        st.start = Instant::now();
                        st.mining_stats = miner::MiningStats::default();
                        println!("통계 초기화됨");
                    },
                    KeyCode::Char('s') => {
                        // 보안 리포트 출력
                        let st = state.lock().unwrap();
                        println!("\n{}", st.generate_security_report());
                    },
                    KeyCode::Char('d') => {
                        // 난이도 수동 조정
                        let mut st = state.lock().unwrap();
                        if st.target_bits < blockchain::Blockchain::MAX_BITS {
                            st.target_bits += 1;
                            println!("난이도 증가: {}", st.target_bits);
                        }
                    },
                    KeyCode::Char('a') => {
                        // 난이도 감소
                        let mut st = state.lock().unwrap();
                        if st.target_bits > blockchain::Blockchain::MIN_BITS {
                            st.target_bits -= 1;
                            println!("난이도 감소: {}", st.target_bits);
                        }
                    },
                    KeyCode::Char('c') => {
                        // 체인 상태 출력
                        let st = state.lock().unwrap();
                        let stats = st.chain.get_advanced_network_stats();
                        println!("\n📊 체인 통계:");
                        println!("   높이: {}", st.chain.height());
                        println!("   체인워크: {}", stats.chain_work);
                        println!("   보안 점수: {:.1}/10", stats.security_score);
                        println!("   체크포인트 수: {}", st.chain.checkpoint_manager.checkpoints.len());
                    },
                    KeyCode::Char('p') => {
                        // 성능 권장사항 출력
                        let st = state.lock().unwrap();
                        let recommendations = st.get_performance_recommendations();
                        println!("\n💡 성능 권장사항:");
                        for rec in recommendations {
                            println!("   {}", rec);
                        }
                    },
                    KeyCode::Char('h') => {
                        // 도움말 출력
                        print_help();
                    },
                    _ => {}
                }
            }
        }

        // CPU 사용률 조절
        std::thread::sleep(Duration::from_millis(5));
    }

    Ok(())
}

fn print_help() {
    println!("\n🔧 키보드 단축키:");
    println!("=====================================");
    println!("q - 안전한 종료");
    println!("m - 채굴 시작/중지 토글");
    println!("r - 통계 초기화");
    println!("s - 보안 리포트 출력");
    println!("d - 난이도 증가");
    println!("a - 난이도 감소");
    println!("c - 체인 상태 출력");
    println!("p - 성능 권장사항 출력");
    println!("h - 이 도움말 출력");
    println!("=====================================\n");
}