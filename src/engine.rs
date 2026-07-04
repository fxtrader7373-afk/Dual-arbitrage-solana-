use crate::{config::AppConfig, db::Db, fees::{self, RiskParams}, model::{Decision, Division, PaperTrade, RuntimeState}, wallet::PAPER_WALLET_ID};
use chrono::Utc;
use rand::Rng;
use std::{sync::Arc, time::Duration};
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use uuid::Uuid;

/// Engine policy:
/// - public_live: never creates fake opportunities. It only records live feed events and waits for
///   quote adapters to produce real reserve/price data.
/// - demo: UI-only random generator, disabled by default and not valid for paper performance.
pub async fn run_engine(cfg: AppConfig, db: Db, state: Arc<RwLock<RuntimeState>>) {
    let mode = cfg.feeds.mode.to_lowercase();
    tokio::spawn(crate::feeds::pumpportal_listener(cfg.clone(), db.clone()));

    if mode != "demo" {
        let _ = db.alert("INFO", "public_live mode: no fake opportunities; waiting for real PumpPortal/RPC events and quote adapters");
        loop {
            tokio::time::sleep(Duration::from_secs(30)).await;
            if state.read().await.paused { continue; }
            // In this safe build, real feed data is stored in raw_events. We do not invent edge,
            // liquidity, or profit. A quote adapter must provide real reserves/output before paper trades.
            let _ = db.alert("DEBUG", "live heartbeat: feeds active, fake/demo opportunity generation disabled");
        }
    }

    warn!("DEMO MODE ENABLED: random opportunities are for dashboard testing only, not paper accuracy");
    let mut slot: u64 = 300_000_000;
    loop {
        tokio::time::sleep(Duration::from_millis(900)).await;
        slot += 1;
        if state.read().await.paused { continue; }

        let opp = demo_opportunity(&cfg, &state, slot).await;
        {
            let mut s = state.write().await;
            s.opportunities_seen += 1;
            if matches!(opp.decision, Decision::Drop) { s.dropped += 1; }
        }
        if let Err(e) = db.insert_opportunity(&opp) { error!("insert opportunity: {e:?}"); }

        if matches!(opp.decision, Decision::ProceedPaper) {
            let slip_noise = rand::thread_rng().gen_range(-0.20..0.15);
            let realized = (opp.final_net_profit_usdc * (1.0 + slip_noise)).max(0.0);
            let t = PaperTrade {
                id: Uuid::new_v4(), opportunity_id: opp.id, wallet_id: PAPER_WALLET_ID.to_string(),
                status: "CLOSED_DEMO".into(), division: opp.division.clone(), symbol: opp.symbol.clone(), route: opp.route.clone(),
                capital_usdc: opp.flash_capital_usdc, expected_final_profit_usdc: opp.final_net_profit_usdc,
                realized_final_profit_usdc: realized, jito_tip_usdc: opp.jito_tip_usdc,
                opened_at: Utc::now(), closed_at: Utc::now(),
                notes: "DEMO ONLY: random UI test; not real paper trading".into(),
            };
            if let Err(e) = db.insert_trade(&t) { error!("insert trade: {e:?}"); }
            if let Err(e) = db.add_balance(PAPER_WALLET_ID, "USDC", realized) { error!("balance update: {e:?}"); }
            let msg = format!("DEMO TRADE {} {} expected ${:.2}, realized ${:.2}", opp.division, opp.symbol, opp.final_net_profit_usdc, realized);
            let _ = db.alert("WARN", &msg);
            let mut s = state.write().await;
            s.paper_trades += 1;
            s.last_alert = msg;
            info!("demo trade executed");
        }
    }
}

async fn demo_opportunity(cfg: &AppConfig, state: &Arc<RwLock<RuntimeState>>, slot: u64) -> crate::model::Opportunity {
    let mut rng = rand::thread_rng();
    let is_pump = rng.gen_bool(0.35);
    let division = if is_pump { Division::AlphaPumpFun } else { Division::CoreCrossDex };
    let reserve = if is_pump { rng.gen_range(12_000.0..16_000.0) } else { rng.gen_range(50_000.0..400_000.0) };
    let pct = rng.gen_range(cfg.bot.min_flash_pct_pool_liquidity..cfg.bot.max_flash_pct_pool_liquidity);
    let capital = reserve * pct;
    let edge_bps = if is_pump { rng.gen_range(-40.0..300.0) } else { rng.gen_range(-15.0..160.0) };
    let estimated_output = capital * (1.0 + edge_bps / 10_000.0);
    let rp = {
        let s = state.read().await;
        RiskParams {
            min_final_profit_usdc: s.min_final_profit_usdc,
            min_flash_pct_pool_liquidity: cfg.bot.min_flash_pct_pool_liquidity,
            max_flash_pct_pool_liquidity: cfg.bot.max_flash_pct_pool_liquidity,
        }
    };
    fees::evaluate(
        division,
        if is_pump { "PUMP_MIG" } else { "SOL/USDC" },
        if is_pump { "pump.fun->Raydium(next-block)" } else { "Raydium->Orca/Meteora" },
        capital, estimated_output, reserve, rp, Some(slot), if is_pump { Some(slot - 1) } else { None }
    )
}
