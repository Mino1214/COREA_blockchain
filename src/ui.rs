use tui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Span, Spans, Text},
    widgets::{Block, Borders, Paragraph, Gauge},
    Frame,
};
use crate::miner::MinerState;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn draw_ui<B: Backend>(f: &mut Frame<B>, state: &MinerState) {
    let size = f.size();

    // 메인 레이아웃
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(8), // Miner Status
            Constraint::Length(5), // Mining Progress
            Constraint::Length(5), // Performance Stats
            Constraint::Length(6), // Current Block Info
        ].as_ref())
        .split(size);

    // 🔧 모든 계산을 미리 수행 (안전한 계산)
    let calculations = calculate_ui_data(state);

    // 메인 컨테이너 (애니메이션 타이틀)
    let main_block = Block::default()
        .title(Span::styled(
            format!(" ⛏️  Corea Adaptive Miner v0.4 {} ⛏️ ", get_loading_animation()),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    // 1️⃣ Miner Status Panel
    let miner_status = create_miner_status_panel(state, &calculations);

    // 2️⃣ Mining Progress Panel (애니메이션 추가)
    let mining_progress = create_mining_progress_panel(state, &calculations);

    // 3️⃣ Performance Stats Panel
    let perf_stats = create_performance_panel(state, &calculations);

    // 4️⃣ Block Info Panel
    let block_info = create_block_info_panel(state);

    // 렌더링
    f.render_widget(main_block, size);
    f.render_widget(miner_status, chunks[0]);
    f.render_widget(mining_progress, chunks[1]);
    f.render_widget(perf_stats, chunks[2]);
    f.render_widget(block_info, chunks[3]);
}

// 📊 UI 데이터 계산 구조체
struct UICalculations {
    mode_str: String,
    chain_height_str: String,
    balance_str: String,
    tries_str: String,
    solved_str: String,
    success_rate: f64,
    runtime: u64,
    runtime_str: String,
    hashrate: f64,
    hashrate_str: String,
    cpu_hashrate_str: String,
    estimated_block_time: String,
    actual_avg_time: String,
    progress_ratio: f64,
    current_difficulty: u32,
    target_tries: u64,
    progress_bar: String,
    empty_bar: String,
}

// 🎭 애니메이션 함수들
fn get_loading_animation() -> &'static str {
    let patterns = ["⚡", "🔥", "💎", "⭐"];
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    patterns[(now / 500) as usize % patterns.len()]
}

fn get_mining_dots() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    let dot_count = ((now / 300) % 4) as usize;
    format!("{}{}", ".".repeat(dot_count), " ".repeat(3 - dot_count))
}

fn get_progress_animation() -> &'static str {
    let patterns = ["▰", "▱"];
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    patterns[(now / 200) as usize % patterns.len()]
}

fn get_hashrate_indicator(hashrate: f64) -> (&'static str, Color) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    let pulse = ((now / 400) % 2) == 0;

    match hashrate {
        h if h > 1000.0 => {
            if pulse { ("🔥", Color::Red) } else { ("⚡", Color::Yellow) }
        },
        h if h > 100.0 => {
            if pulse { ("⚡", Color::Yellow) } else { ("💨", Color::Green) }
        },
        _ => {
            if pulse { ("💭", Color::Blue) } else { ("💤", Color::Gray) }
        }
    }
}

fn get_spinning_wheel() -> &'static str {
    let spinner = ["◐", "◓", "◑", "◒"];
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    spinner[(now / 150) as usize % spinner.len()]
}

fn calculate_ui_data(state: &MinerState) -> UICalculations {
    // 기존 계산 로직 유지
    let mode_str = format!("{:?}", state.mode);
    let chain_height_str = state.chain_height().to_string();
    let balance_str = format!("{} CORE", state.balance());
    let tries_str = state.tries.to_string();
    let solved_str = state.solved.to_string();

    let success_rate = if state.tries > 0 {
        (state.solved as f64 / state.tries as f64) * 100.0
    } else {
        0.0
    };

    let runtime = state.start.elapsed().as_secs();
    let runtime_str = format!("{}s", runtime);
    let hashrate = if runtime > 0 {
        state.tries as f64 / runtime as f64
    } else {
        0.0
    };
    let hashrate_str = format!("{:.2} H/s", hashrate);

    let cpu_hashrate_str = match state.cpu_hashrate {
        Some(rate) => format!("{} H/s", rate),
        None => format!("측정중{}", get_mining_dots()),
    };

    let estimated_block_time = if let Some(cpu_rate) = state.cpu_hashrate {
        if cpu_rate > 0 {
            let target_tries = 2_u64.pow(state.target_bits);
            let est_seconds = target_tries as f64 / cpu_rate as f64;
            format!("{:.1}분", est_seconds / 60.0)
        } else {
            format!("계산중{}", get_mining_dots())
        }
    } else {
        format!("측정중{}", get_mining_dots())
    };

    let actual_avg_time = if state.solved > 0 && runtime > 0 {
        let avg_seconds = runtime as f64 / state.solved as f64;
        format!("{:.1}분", avg_seconds / 60.0)
    } else {
        "데이터 없음".to_string()
    };

    let current_difficulty = state.target_bits;
    let target_tries = 2_u64.pow(current_difficulty);
    let current_block_tries = if target_tries > 0 {
        state.tries % target_tries
    } else {
        0
    };
    let progress_ratio = if target_tries > 0 {
        (current_block_tries as f64 / target_tries as f64 * 100.0).min(100.0)
    } else {
        0.0
    };

    // 애니메이션이 적용된 진행률 바
    let filled_blocks = (progress_ratio / 10.0) as usize;
    let progress_bar = if filled_blocks > 0 {
        format!("{}{}",
                "█".repeat(filled_blocks.saturating_sub(1)),
                if filled_blocks < 10 { get_progress_animation() } else { "█" }
        )
    } else {
        String::new()
    };
    let empty_bar = "░".repeat(10 - filled_blocks);

    UICalculations {
        mode_str,
        chain_height_str,
        balance_str,
        tries_str,
        solved_str,
        success_rate,
        runtime,
        runtime_str,
        hashrate,
        hashrate_str,
        cpu_hashrate_str,
        estimated_block_time,
        actual_avg_time,
        progress_ratio,
        current_difficulty,
        target_tries,
        progress_bar,
        empty_bar,
    }
}

fn create_miner_status_panel(state: &MinerState, calc: &UICalculations) -> Paragraph<'static> {
    let status_icon_color = if state.is_mining {
        let (icon, color) = get_hashrate_indicator(calc.hashrate);
        (format!("MINING {} ", icon), color)
    } else {
        ("IDLE 💤 ".to_string(), Color::Gray)
    };

    Paragraph::new(Text::from(vec![
        Spans::from(vec![
            Span::styled("🔗 Address: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(state.address.clone(), Style::default().fg(Color::White)),
        ]),
        Spans::from(vec![
            Span::styled("⚙️  Mode: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(format!("{:?}", state.mode), Style::default().fg(Color::Cyan)),
        ]),
        Spans::from(vec![
            Span::styled("💻 CPU 성능: ", Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)),
            Span::styled(calc.cpu_hashrate_str.clone(), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Spans::from(vec![
            Span::styled("📊 Chain Height: ", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
            Span::styled(calc.chain_height_str.clone(), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Spans::from(vec![
            Span::styled("💰 Balance: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(calc.balance_str.clone(), Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Spans::from(vec![
            Span::styled("🎯 Status: ", Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)),
            Span::styled(status_icon_color.0, Style::default().fg(status_icon_color.1).add_modifier(Modifier::BOLD)),
        ]),
    ]))
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green))
            .title(Span::styled(
                format!(" 📋 Miner Status {} ", get_spinning_wheel()),
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            )))
}

fn create_mining_progress_panel(_state: &MinerState, calc: &UICalculations) -> Paragraph<'static> {
    let progress_color = if calc.progress_ratio > 80.0 {
        Color::Red
    } else if calc.progress_ratio > 50.0 {
        Color::Yellow
    } else {
        Color::Green
    };

    Paragraph::new(Text::from(vec![
        Spans::from(vec![
            Span::styled("🔥 Progress: ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{:.1}%", calc.progress_ratio),
                Style::default().fg(progress_color).add_modifier(Modifier::BOLD)
            ),
        ]),
        Spans::from(vec![
            Span::styled("   [", Style::default().fg(Color::Gray)),
            Span::styled(calc.progress_bar.clone(), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(calc.empty_bar.clone(), Style::default().fg(Color::DarkGray)),
            Span::styled("]", Style::default().fg(Color::Gray)),
        ]),
        Spans::from(vec![
            Span::styled("🎲 Difficulty: ", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
            Span::styled(calc.current_difficulty.to_string(), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled(format!(" (Target: {})", calc.target_tries), Style::default().fg(Color::Gray)),
        ]),
    ]))
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red))
            .title(Span::styled(
                format!(" 🔥 Mining Progress {} ", get_loading_animation()),
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
            )))
}

fn create_performance_panel(_state: &MinerState, calc: &UICalculations) -> Paragraph<'static> {
    let (hashrate_icon, hashrate_color) = get_hashrate_indicator(calc.hashrate);

    Paragraph::new(Text::from(vec![
        Spans::from(vec![
            Span::styled("⏱️  Runtime: ", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
            Span::styled(calc.runtime_str.clone(), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled("  🎯 Tries: ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::styled(calc.tries_str.clone(), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
        Spans::from(vec![
            Span::styled(format!("{} Hashrate: ", hashrate_icon), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::styled(calc.hashrate_str.clone(), Style::default().fg(hashrate_color).add_modifier(Modifier::BOLD)),
            Span::styled("  ✅ Solved: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(calc.solved_str.clone(), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(format!(" ({:.2}%)", calc.success_rate), Style::default().fg(Color::Yellow)),
        ]),
        Spans::from(vec![
            Span::styled("🕐 예상: ", Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)),
            Span::styled(calc.estimated_block_time.clone(), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled("  📈 실제: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(calc.actual_avg_time.clone(), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ]),
    ]))
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan))
            .title(Span::styled(
                format!(" ⚡ Performance Analytics {} ", get_spinning_wheel()),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
            )))
}

fn create_block_info_panel(state: &MinerState) -> Paragraph<'static> {
    let last_block_hash = state.last_block_hash();
    let current_hash = state.last_hash.clone();

    // 해시가 변경되고 있다는 것을 시각적으로 표현
    let hash_indicator = if state.is_mining {
        get_loading_animation()
    } else {
        "🔒"
    };

    Paragraph::new(Text::from(vec![
        Spans::from(vec![
            Span::styled("🔒 Last Block: ", Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)),
        ]),
        Spans::from(vec![
            Span::styled(format!("   {}", last_block_hash), Style::default().fg(Color::Gray)),
        ]),
        Spans::from(vec![
            Span::styled(format!("{} Current Hash: ", hash_indicator), Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Spans::from(vec![
            Span::styled(format!("   {}", current_hash), Style::default().fg(Color::Gray)),
        ]),
    ]))
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Blue))
            .title(Span::styled(
                format!(" 🔗 Block Information {} ", get_spinning_wheel()),
                Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)
            )))
}