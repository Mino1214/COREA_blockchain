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
use p2p::{run_server, broadcast, Message, P2PState};
use std::env;
use crate::blockchain::Blockchain;
use crate::miner::{MinerState, NodeMode};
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
    let args: Vec<String> = env::args().collect();
    let port: u16 = args.get(1).unwrap_or(&"6000".to_string())
        .parse()
        .expect("Port must be a number");
    let mode_str = args.get(2).map(String::as_str).unwrap_or("full");
    let data_dir = args.get(3).map(String::as_str).unwrap_or("./data");
    let keep: usize = args.get(4).unwrap_or(&"200".to_string()).parse().unwrap_or(200);
    let mode = parse_mode(mode_str, keep);

    // 새로운 지갑 생성
    let wallet = Wallet::new();
    println!("🔑 New Wallet created!");
    println!("   Address: {}", wallet.address());
    println!("   Public:  {:?}", wallet.public);
    println!("   Private: {:?}", wallet.secret); // 노출 주의!

    let addr = wallet.address();
    let target_bits = 8u32; // 테스트 난이도

    println!("🚀 Starting Corea Node at 127.0.0.1:{} | addr={}", port, addr);

    // State 및 Blockchain 초기화
    let state = Arc::new(Mutex::new(MinerState::new(
        addr.clone(),
        target_bits,
        mode,
    )));

    let chain_ref = Arc::new(Mutex::new(Blockchain::load_or_init("./data/chain.json")));
    let p2p = P2PState::new(chain_ref.clone(), state.clone());

    // Peer 설정
    if port == 6000 {
        p2p.add_peer("127.0.0.1:6001".to_string());
    }
    if port == 6001 {
        p2p.add_peer("127.0.0.1:6000".to_string());
    }

    // 🔥 하나의 Runtime만 생성
    let rt = Runtime::new()?;

    // P2P 서버 시작
    let p2p_for_server = p2p.clone();
    rt.spawn(async move {
        run_server(port, p2p_for_server).await;
    });

    // 백그라운드 채굴 태스크 시작
    let state_for_mining = state.clone();
    let chain_for_mining = chain_ref.clone();
    let p2p_for_mining = p2p.clone();

    rt.spawn(async move {
        mining_loop(state_for_mining, chain_for_mining, p2p_for_mining).await;
    });

    // UI 설정
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // UI 메인 루프 (동기적) - 🔥 수정된 부분
    let result = ui_loop(&mut terminal, state.clone());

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

// 채굴 로직을 별도 함수로 분리
async fn mining_loop(
    state: Arc<Mutex<MinerState>>,
    chain: Arc<Mutex<Blockchain>>,
    p2p: P2PState,
) {
    loop {
        let epoch = Utc::now().timestamp() as u64 / 900;

        // 체인 동기화
        {
            let mut st = state.lock().unwrap();
            let mut chain_guard = chain.lock().unwrap();

            if chain_guard.is_stronger_than(&st.chain) {
                st.chain = chain_guard.clone();
            } else if st.chain.is_stronger_than(&chain_guard) {
                *chain_guard = st.chain.clone();
            }
        }

        // 채굴 파라미터 준비
        let (prev_hash, index) = {
            let st = state.lock().unwrap();
            (st.chain.last_hash(), st.chain.chain.len() as u64)
        };

        // 채굴은 블로킹 태스크에서 실행
        if let Ok(mined_result) = tokio::task::spawn_blocking({
            let state_clone = state.clone();
            move || {
                let mut st = state_clone.lock().unwrap();
                st.mine(epoch, &prev_hash, index, 100)
            }
        }).await {
            if let Some(block) = mined_result {
                // 채굴 성공 시 처리
                let mut st = state.lock().unwrap();
                let mut chain_guard = chain.lock().unwrap();

                if st.chain.add_validated_block(block.clone(), "./data/chain.json") {
                    st.solved += 1;
                    st.last_hash = block.hash[..16].to_string();
                    st.add_log(&format!("✅ SOLVED block {} (epoch={})", index, epoch));

                    *chain_guard = st.chain.clone();
                    let _ = crate::storage::save_chain("./data/chain.json", &chain_guard);

                    // 브로드캐스트
                    let msg = Message::NewBlock { block };
                    let p2p_clone = p2p.clone();
                    tokio::spawn(async move {
                        broadcast(&p2p_clone, &msg).await;
                    });
                }
            }
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

// 🔥🔥🔥 수정된 UI 루프 - 애니메이션이 제대로 작동하도록 개선
fn ui_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    state: Arc<Mutex<MinerState>>,
) -> Result<(), Box<dyn Error>> {
    let mut last_update = Instant::now();
    const UI_UPDATE_INTERVAL: Duration = Duration::from_millis(150); // 애니메이션을 위한 빠른 업데이트

    loop {
        let now = Instant::now();

        // 🎯 정기적으로 UI 업데이트 (애니메이션을 위해 필수!)
        if now.duration_since(last_update) >= UI_UPDATE_INTERVAL {
            let st = state.lock().unwrap();
            terminal.draw(|f| draw_ui(f, &st))?;
            drop(st); // 락 빠르게 해제
            last_update = now;
        }

        // ⌨️ 키 입력 체크 (논블로킹)
        if event::poll(Duration::from_millis(10))? { // 짧은 타임아웃
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('m') => {
                        // 채굴 토글 기능 추가
                        let mut st = state.lock().unwrap();
                        st.is_mining = !st.is_mining;
                    },
                    KeyCode::Char('r') => {
                        // 통계 리셋 기능 추가
                        let mut st = state.lock().unwrap();
                        st.tries = 0;
                        st.solved = 0;
                        st.start = Instant::now();
                    },
                    _ => {}
                }
            }
        }

        // CPU 사용률 조절을 위한 짧은 대기
        std::thread::sleep(Duration::from_millis(5));
    }

    Ok(())
}