use crate::{config::AppConfig, db::Db, model::RuntimeState, wallet::PAPER_WALLET_ID};
use std::{sync::Arc, time::Duration};
use teloxide::prelude::*;
use tokio::sync::RwLock;
use tracing::info;

pub async fn run(cfg: AppConfig, db: Db, state: Arc<RwLock<RuntimeState>>) {
    if !cfg.telegram.enabled || cfg.telegram.token.trim().is_empty() {
        info!("telegram disabled");
        return;
    }
    let allowed = cfg.telegram.allowed_chat_ids.clone();
    let bot = Bot::new(cfg.telegram.token.clone());

    if cfg.telegram.hourly_alerts {
        spawn_periodic(bot.clone(), db.clone(), allowed.clone(), 1, Duration::from_secs(3600));
    }
    if cfg.telegram.daily_overview {
        spawn_periodic(bot.clone(), db.clone(), allowed.clone(), 24, Duration::from_secs(86400));
    }

    teloxide::repl(bot, move |bot: Bot, msg: Message| {
        let allowed = allowed.clone();
        let db = db.clone();
        let state = state.clone();
        async move {
            let chat_id = msg.chat.id.0;
            if !allowed.is_empty() && !allowed.contains(&chat_id) {
                bot.send_message(msg.chat.id, "Unauthorized chat id.").await?;
                return respond(());
            }
            let text = msg.text().unwrap_or("").trim();
            let reply = handle(text, &db, &state).await.unwrap_or_else(|e| format!("ERR: {e:?}"));
            bot.send_message(msg.chat.id, reply).await?;
            respond(())
        }
    }).await;
}

fn spawn_periodic(bot: Bot, db: Db, chats: Vec<i64>, hours: i64, every: Duration) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(every).await;
            let msg = db.overview(hours).unwrap_or_else(|e| format!("overview error: {e:?}"));
            for id in &chats {
                let _ = bot.send_message(ChatId(*id), msg.clone()).await;
            }
        }
    });
}

async fn handle(text: &str, db: &Db, state: &Arc<RwLock<RuntimeState>>) -> anyhow::Result<String> {
    let mut parts = text.split_whitespace();
    let cmd = parts.next().unwrap_or("");
    match cmd {
        "/start" | "/help" => Ok("Commands: /status /pause /resume /balance /opps /logs /overview /day /set_min_profit N /panic".into()),
        "/status" => {
            let s = state.read().await;
            Ok(format!("paused={} opps={} trades={} dropped={} min_profit=${:.2} flash={} liquidity\nlast={}", s.paused, s.opportunities_seen, s.paper_trades, s.dropped, s.min_final_profit_usdc, s.flash_pct_range, s.last_alert))
        }
        "/pause" => { state.write().await.paused = true; db.alert("WARN", "paused by telegram")?; Ok("Paused. Listeners stay alive; paper execution stopped.".into()) }
        "/resume" => { state.write().await.paused = false; db.alert("INFO", "resumed by telegram")?; Ok("Resumed paper execution.".into()) }
        "/balance" => Ok(format!("USDC=${:.4}\nSOL={:.4}", db.balance(PAPER_WALLET_ID, "USDC")?, db.balance(PAPER_WALLET_ID, "SOL")?)),
        "/opps" | "/trades" => Ok(db.latest_lines()?.join("\n")),
        "/logs" => Ok(db.latest_alerts(12)?.join("\n")),
        "/overview" => Ok(db.overview(1)?),
        "/day" => Ok(db.overview(24)?),
        "/set_min_profit" => {
            let v: f64 = parts.next().unwrap_or("").parse()?;
            state.write().await.min_final_profit_usdc = v;
            db.alert("INFO", &format!("min profit set to {v}"))?;
            Ok(format!("min_final_profit_usdc=${v:.2}"))
        }
        "/set_max_cap" | "/set_flash_pct" => Ok("Flash size is corrected to 8%-10% of live pool liquidity. Edit config min_flash_pct_pool_liquidity/max_flash_pct_pool_liquidity and restart for safety.".into()),
        "/panic" => {
            let mut s = state.write().await;
            s.paused = true;
            s.last_alert = "PANIC: paused by operator".into();
            db.alert("CRITICAL", "panic command received")?;
            Ok("PANIC accepted. Bot paused. No live executor exists in this build.".into())
        }
        _ => Ok("Unknown command. Use /help".into()),
    }
}
