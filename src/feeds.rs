use crate::{config::AppConfig, db::Db};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

pub async fn pumpportal_listener(cfg: AppConfig, db: Db) {
    let url = cfg.feeds.pumpportal_ws.clone();
    loop {
        match connect_async(&url).await {
            Ok((mut ws, _)) => {
                info!("connected PumpPortal websocket");
                let sub = json!({"method":"subscribeMigration"}).to_string();
                if let Err(e) = ws.send(Message::Text(sub)).await { warn!("PumpPortal subscribe failed: {e:?}"); }
                while let Some(msg) = ws.next().await {
                    match msg {
                        Ok(Message::Text(txt)) => {
                            let event_type = if txt.to_lowercase().contains("migration") { "migration" } else { "message" };
                            let _ = db.insert_event("pumpportal", event_type, &txt);
                        }
                        Ok(Message::Binary(bin)) => { let _ = db.insert_event("pumpportal", "binary", &format!("{} bytes", bin.len())); }
                        Err(e) => { error!("PumpPortal ws error: {e:?}"); break; }
                        _ => {}
                    }
                }
            }
            Err(e) => error!("PumpPortal connect error: {e:?}"),
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}
