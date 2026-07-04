mod config;
mod db;
mod engine;
mod feeds;
mod fees;
mod model;
mod telegram;
mod tui;
mod wallet;

use clap::Parser;
use config::{AppConfig, Args};
use model::RuntimeState;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?)).init();
    let args = Args::parse();
    let cfg = AppConfig::load(&args.config)?;
    let db = db::Db::open(&cfg.bot.database_path)?;
    wallet::init(&db)?;
    db.alert("INFO", &format!("{} started in paper-only mode", cfg.bot.name))?;

    let state = Arc::new(RwLock::new(RuntimeState {
        paused: cfg.bot.start_paused,
        min_final_profit_usdc: cfg.bot.min_final_profit_usdc,
        flash_pct_range: format!("{:.0}%-{:.0}%", cfg.bot.min_flash_pct_pool_liquidity*100.0, cfg.bot.max_flash_pct_pool_liquidity*100.0),
        last_alert: "boot complete".into(),
        opportunities_seen: 0,
        paper_trades: 0,
        dropped: 0,
    }));

    let engine_cfg = cfg.clone();
    let engine_db = db.clone();
    let engine_state = state.clone();
    tokio::spawn(async move { engine::run_engine(engine_cfg, engine_db, engine_state).await; });

    let tg_cfg = cfg.clone();
    let tg_db = db.clone();
    let tg_state = state.clone();
    tokio::spawn(async move { telegram::run(tg_cfg, tg_db, tg_state).await; });

    if cfg.tui.enabled && !args.no_tui {
        tui::run(db, state, cfg.tui.refresh_ms, cfg.tui.log_lines).await?;
    } else {
        tokio::signal::ctrl_c().await?;
    }
    Ok(())
}
