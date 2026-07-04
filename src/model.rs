use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Division { CoreCrossDex, AlphaPumpFun }

impl std::fmt::Display for Division {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::CoreCrossDex => write!(f, "CORE"), Self::AlphaPumpFun => write!(f, "ALPHA") }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Decision { ProceedPaper, Drop }

impl std::fmt::Display for Decision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::ProceedPaper => write!(f, "PROCEED_PAPER"), Self::Drop => write!(f, "DROP") }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: Uuid,
    pub division: Division,
    pub symbol: String,
    pub route: String,
    pub flash_capital_usdc: f64,
    pub gross_profit_usdc: f64,
    pub structural_deductions_usdc: f64,
    pub pre_tip_net_usdc: f64,
    pub jito_tip_usdc: f64,
    pub final_net_profit_usdc: f64,
    pub decision: Decision,
    pub reason: String,
    pub observed_slot: Option<u64>,
    pub migration_slot: Option<u64>,
    pub landed_slot: Option<u64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperTrade {
    pub id: Uuid,
    pub opportunity_id: Uuid,
    pub wallet_id: String,
    pub status: String,
    pub division: Division,
    pub symbol: String,
    pub route: String,
    pub capital_usdc: f64,
    pub expected_final_profit_usdc: f64,
    pub realized_final_profit_usdc: f64,
    pub jito_tip_usdc: f64,
    pub opened_at: DateTime<Utc>,
    pub closed_at: DateTime<Utc>,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct RuntimeState {
    pub paused: bool,
    pub min_final_profit_usdc: f64,
    pub flash_pct_range: String,
    pub last_alert: String,
    pub opportunities_seen: u64,
    pub paper_trades: u64,
    pub dropped: u64,
}
