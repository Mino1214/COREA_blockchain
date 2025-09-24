/// 서버 루프
use crate::block::Block;
use serde::{Serialize, Deserialize};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::{Arc, Mutex};
use crate::blockchain::Blockchain;
use crate::miner::{meets_target, MinerState};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum Message {
    NewBlock { block: Block },
    RequestChain,
    ChainResponse { chain: Vec<Block> },
    NewPeer { addr: String },
}

#[derive(Clone)]
pub struct P2PState {
    pub peers: Arc<Mutex<Vec<String>>>,
    pub chain: Arc<Mutex<Blockchain>>,
    pub state: Arc<Mutex<MinerState>>,
}

impl P2PState {
    pub fn new(chain: Arc<Mutex<Blockchain>>, state: Arc<Mutex<MinerState>>) -> Self {
        P2PState {
            peers: Arc::new(Mutex::new(vec![])),
            chain,
            state,
        }
    }

    pub fn add_peer(&self, addr: String) {
        if let Ok(mut peers) = self.peers.lock() {
            if !peers.contains(&addr) {
                // 중요한 이벤트만 출력
                println!("🤝 New peer: {}", addr);
                peers.push(addr);
            }
        }
    }

    pub fn get_peers(&self) -> Vec<String> {
        self.peers.lock().unwrap_or_else(|_| {
            // 에러만 출력
            eprintln!("❌ Failed to lock peers mutex");
            std::process::exit(1);
        }).clone()
    }
}

/// 서버 루프
pub async fn run_server(port: u16, p2p: P2PState) {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("Failed to bind");

    // 서버 시작 시에만 출력
    println!("🌐 P2P server listening on port {}", port);

    loop {
        match listener.accept().await {
            Ok((mut socket, _addr)) => {
                // 연결 로그 제거 (너무 많이 출력됨)
                let p2p_clone = p2p.clone();

                tokio::spawn(async move {
                    let mut buf = vec![0; 8192];

                    match socket.read(&mut buf).await {
                        Ok(n) => {
                            if n == 0 {
                                return;
                            }

                            let msg = match serde_json::from_slice::<Message>(&buf[..n]) {
                                Ok(msg) => msg,
                                Err(_e) => {
                                    // 파싱 에러 로그 제거 (너무 많이 출력됨)
                                    return;
                                }
                            };

                            handle_message(msg, &p2p_clone, &mut socket).await;
                        }
                        Err(_e) => {
                            // 소켓 에러 로그 제거
                            return;
                        }
                    }
                });
            }
            Err(_e) => {
                // 연결 수락 에러 로그 제거
                continue;
            }
        }
    }
}

/// 간소화된 메시지 처리 함수
async fn handle_message(msg: Message, p2p: &P2PState, socket: &mut TcpStream) {
    match msg {
        Message::NewBlock { block } => {
            // 블록 수신 로그도 제거 (너무 많이 출력됨)

            enum NextAction { None, RequestChain(Vec<u8>) }

            let next = {
                let mut bc = match p2p.chain.lock() {
                    Ok(bc) => bc,
                    Err(_) => return,
                };

                if let Some(prev) = bc.chain.last() {
                    if block.prev_hash == prev.hash && block.index == prev.index + 1 {
                        if validate_block(&block, prev, block.header.bits) {
                            bc.chain.push(block.clone());
                            let _ = crate::storage::save_chain("./data/chain.json", &bc);

                            // 블록 추가 로그 제거 (너무 많이 출력됨)

                            if let Ok(mut st) = p2p.state.lock() {
                                st.chain = bc.clone();
                            }

                            NextAction::None
                        } else {
                            NextAction::None
                        }
                    } else {
                        // 체인 동기화 필요시만 출력
                        println!("🔄 Requesting chain sync...");
                        let request = Message::RequestChain;
                        let data = serde_json::to_vec(&request).unwrap_or_default();
                        NextAction::RequestChain(data)
                    }
                } else {
                    if block.index == 0 {
                        bc.chain.push(block.clone());
                        let _ = crate::storage::save_chain("./data/chain.json", &bc);
                        NextAction::None
                    } else {
                        NextAction::None
                    }
                }
            };

            if let NextAction::RequestChain(data) = next {
                let _ = socket.write_all(&data).await;
            }
        }

        Message::RequestChain => {
            // 체인 요청 로그 제거
            let data_opt = {
                if let Ok(bc) = p2p.chain.lock() {
                    serde_json::to_vec(&Message::ChainResponse { chain: bc.chain.clone() }).ok()
                } else {
                    None
                }
            };

            if let Some(data) = data_opt {
                let _ = socket.write_all(&data).await;
            }
        }

        Message::ChainResponse { chain: other_chain } => {
            let replaced = {
                let mut bc = match p2p.chain.lock() {
                    Ok(bc) => bc,
                    Err(_) => return,
                };

                if other_chain.len() > bc.chain.len() && validate_chain(&other_chain) {
                    let old_height = bc.chain.len();
                    bc.chain = other_chain;

                    let _ = crate::storage::save_chain("./data/chain.json", &bc);

                    if let Ok(mut st) = p2p.state.lock() {
                        st.chain = bc.clone();
                    }

                    // 중요한 체인 교체만 출력
                    println!("🔄 Chain replaced: {} → {} blocks", old_height, bc.chain.len());
                    true
                } else {
                    false
                }
            };

            // 추가 로그 제거
        }

        Message::NewPeer { addr } => {
            p2p.add_peer(addr.clone());
            // add_peer에서 이미 출력하므로 중복 제거
        }
    }
}

/// 메시지 전송 (에러 로그만 남김)
pub async fn send_message(addr: &str, msg: &Message) {
    match TcpStream::connect(addr).await {
        Ok(mut stream) => {
            match serde_json::to_vec(msg) {
                Ok(data) => {
                    if let Err(_e) = stream.write_all(&data).await {
                        // 전송 에러 로그 제거 (너무 많이 출력됨)
                    }
                }
                Err(_e) => {
                    // 직렬화 에러 로그 제거
                }
            }
        }
        Err(_e) => {
            // 연결 에러 로그 제거 (오프라인 피어들 때문에 너무 많이 출력됨)
        }
    }
}

/// 브로드캐스트
pub async fn broadcast(p2p: &P2PState, msg: &Message) {
    let peers = p2p.get_peers();
    for peer in peers {
        send_message(&peer, msg).await;
    }
}

/// 블록 검증 (에러 로그만 남김)
pub fn validate_block(block: &Block, prev: &Block, target_bits: u32) -> bool {
    // 1. 체인 연결 확인
    if block.prev_hash != prev.hash {
        return false;
    }

    // 2. 인덱스 연속성 확인
    if block.index != prev.index + 1 {
        return false;
    }

    // 3. 블록 해시 검증
    let calc_hash = Block::calculate_hash(&block.header);
    if block.hash != calc_hash {
        return false;
    }

    // 4. 난이도 확인
    match hex::decode(&block.hash) {
        Ok(digest) => {
            if !meets_target(&digest, target_bits) {
                return false;
            }
        }
        Err(_) => {
            return false;
        }
    }

    // 5. 트랜잭션 검증
    for tx in &block.txs {
        if tx.from != "network" && tx.signature.is_none() {
            return false;
        }
    }

    true
}

/// 전체 체인 검증
pub fn validate_chain(chain: &[Block]) -> bool {
    if chain.is_empty() {
        return false;
    }

    // 제네시스 블록 검증
    let genesis = &chain[0];
    if genesis.index != 0 || genesis.prev_hash != "0" {
        return false;
    }

    // 각 블록 검증
    for i in 1..chain.len() {
        if !validate_block(&chain[i], &chain[i-1], chain[i].header.bits) {
            return false;
        }
    }

    true
}