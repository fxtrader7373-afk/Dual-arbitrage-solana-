use crate::{db::Db, model::RuntimeState, wallet::PAPER_WALLET_ID};
use crossterm::{event::{self, Event, KeyCode}, execute, terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}};
use ratatui::{backend::CrosstermBackend, layout::{Constraint, Direction, Layout}, style::{Color, Modifier, Style}, text::{Line, Span}, widgets::{Block, Borders, Gauge, Paragraph, Wrap}, Terminal};
use std::{io, sync::Arc, time::Duration};
use tokio::sync::RwLock;

pub async fn run(db: Db, state: Arc<RwLock<RuntimeState>>, refresh_ms: u64, log_lines: usize) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        let s = state.read().await.clone();
        let usdc = db.balance(PAPER_WALLET_ID, "USDC").unwrap_or(0.0);
        let sol = db.balance(PAPER_WALLET_ID, "SOL").unwrap_or(0.0);
        let opp_lines = db.latest_lines().unwrap_or_default();
        let logs = db.latest_alerts(log_lines).unwrap_or_default();
        let overview_1h = db.overview(1).unwrap_or_default();
        let overview_24h = db.overview(24).unwrap_or_default();
        terminal.draw(|f| {
            let root = Layout::default().direction(Direction::Vertical)
                .constraints([Constraint::Length(8), Constraint::Length(3), Constraint::Min(12), Constraint::Length(6)]).split(f.size());
            let top_cols = Layout::default().direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(45), Constraint::Percentage(30), Constraint::Percentage(25)]).split(root[0]);

            let status_color = if s.paused { Color::Red } else { Color::Green };
            let header = Paragraph::new(vec![
                Line::from(vec![Span::styled("◢ DUAL-MEV PAPER COMMAND CENTER ◣", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))]),
                Line::from(vec![Span::raw("Mode: "), Span::styled("PUBLIC/FREE RPC + PAPER ONLY", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))]),
                Line::from(vec![Span::raw("State: "), Span::styled(if s.paused { "PAUSED" } else { "RUNNING" }, Style::default().fg(status_color).add_modifier(Modifier::BOLD))]),
                Line::from(format!("Flash sizing: {} of live pool liquidity", s.flash_pct_range)),
            ]).block(Block::default().title("CEO Gate").borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)));
            f.render_widget(header, top_cols[0]);

            let wallet = Paragraph::new(vec![
                Line::from(Span::styled("Paper Wallet", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))),
                Line::from(format!("USDC  ${:.4}", usdc)),
                Line::from(format!("SOL   {:.4}", sol)),
                Line::from(format!("Min final profit ${:.2}", s.min_final_profit_usdc)),
            ]).block(Block::default().title("Treasury").borders(Borders::ALL).border_style(Style::default().fg(Color::Magenta)));
            f.render_widget(wallet, top_cols[1]);

            let metrics = Paragraph::new(vec![
                Line::from(format!("Opportunities: {}", s.opportunities_seen)),
                Line::from(format!("Paper trades:  {}", s.paper_trades)),
                Line::from(format!("Dropped:       {}", s.dropped)),
                Line::from(format!("Last: {}", s.last_alert)),
            ]).wrap(Wrap { trim: true }).block(Block::default().title("Live Metrics").borders(Borders::ALL).border_style(Style::default().fg(Color::Green)));
            f.render_widget(metrics, top_cols[2]);

            let drop_ratio = if s.opportunities_seen == 0 { 0.0 } else { s.dropped as f64 / s.opportunities_seen as f64 };
            let gauge = Gauge::default()
                .block(Block::default().title("Risk Rejection Ratio").borders(Borders::ALL))
                .gauge_style(Style::default().fg(if drop_ratio > 0.7 { Color::Red } else { Color::Green }))
                .ratio(drop_ratio.min(1.0));
            f.render_widget(gauge, root[1]);

            let mid_cols = Layout::default().direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(55), Constraint::Percentage(45)]).split(root[2]);
            let opps = Paragraph::new(if opp_lines.is_empty() { "No real opportunities yet. In public_live mode the bot refuses fake math.".into() } else { opp_lines.join("\n") })
                .wrap(Wrap { trim: false })
                .block(Block::default().title("Moderator Scan — Opportunities").borders(Borders::ALL).border_style(Style::default().fg(Color::Yellow)));
            f.render_widget(opps, mid_cols[0]);
            let log_widget = Paragraph::new(logs.join("\n"))
                .wrap(Wrap { trim: false })
                .block(Block::default().title("Live Logs / Alerts").borders(Borders::ALL).border_style(Style::default().fg(Color::Blue)));
            f.render_widget(log_widget, mid_cols[1]);

            let footer = Paragraph::new(vec![
                Line::from(format!("{}", overview_1h)),
                Line::from(format!("{}", overview_24h)),
                Line::from("q=quit TUI | p=pause/resume | Telegram hourly/day overview if enabled"),
            ]).block(Block::default().title("Overview").borders(Borders::ALL).border_style(Style::default().fg(Color::White)));
            f.render_widget(footer, root[3]);
        })?;
        if event::poll(Duration::from_millis(refresh_ms))? {
            if let Event::Key(k) = event::read()? {
                match k.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('p') => { let mut w = state.write().await; w.paused = !w.paused; }
                    _ => {}
                }
            }
        }
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
