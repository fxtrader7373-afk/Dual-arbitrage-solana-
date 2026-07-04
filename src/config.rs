use anyhow::Context;
use clap::Parser;
use serde::Deserialize;

#[derive(Parser, Debug)]
pub struct Args {
    #[arg(short, long, default_value = "config.toml")]
    pub config: String,
    #[arg(long, default_value_t = false)]
    pub no_tui: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub bot: BotConfig,
    pub feeds: FeedConfig,
    pub telegram: TelegramConfig,
    pub tui: TuiConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BotConfig {
    pub name: String,
    pub database_path: String,
    pub paper_only: bool,
    pub start_paused: bool,
    pub min_final_profit_usdc: f64,
    pub min_flash_pct_pool_liquidity: f64,
    pub max_flash_pct_pool_liquidity: f64,
    pub pump_migration_min_liquidity_usdc: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FeedConfig {
    pub mode: String,
    pub pumpportal_ws: String,
    pub solana_rpc_endpoints: Vec<String>,
    pub helius_rpc: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TelegramConfig {
    pub enabled: bool,
    pub token: String,
    pub allowed_chat_ids: Vec<i64>,
    pub hourly_alerts: bool,
    pub daily_overview: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TuiConfig {
    pub enabled: bool,
    pub refresh_ms: u64,
    pub log_lines: usize,
}

impl AppConfig {
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
        let cfg: Self = toml::from_str(&raw).context("parsing config toml")?;
        if !cfg.bot.paper_only { anyhow::bail!("paper_only=false is blocked in this build"); }
        if cfg.bot.min_flash_pct_pool_liquidity < 0.0 || cfg.bot.max_flash_pct_pool_liquidity > 0.10 || cfg.bot.min_flash_pct_pool_liquidity > cfg.bot.max_flash_pct_pool_liquidity {
            anyhow::bail!("flash liquidity pct must be sane and max <= 10%");
        }
        Ok(cfg)
    }
}
