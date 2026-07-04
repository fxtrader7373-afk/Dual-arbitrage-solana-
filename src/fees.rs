use crate::model::{Decision, Division, Opportunity};
use chrono::Utc;
use uuid::Uuid;

pub const FLASH_LOAN_FEE_RATE: f64 = 0.0005;
pub const DEX_FEE_RATE_PER_SWAP: f64 = 0.003;
pub const ROUND_TRIP_DEX_SWAPS: f64 = 2.0;
pub const JITO_TIP_RATE_OF_PRE_TIP_NET: f64 = 0.25;

#[derive(Debug, Clone)]
pub struct RiskParams {
    pub min_final_profit_usdc: f64,
    pub min_flash_pct_pool_liquidity: f64,
    pub max_flash_pct_pool_liquidity: f64,
}

pub fn evaluate(
    division: Division,
    symbol: impl Into<String>,
    route: impl Into<String>,
    flash_capital_usdc: f64,
    estimated_output_usdc: f64,
    target_pool_reserve_usdc: f64,
    params: RiskParams,
    observed_slot: Option<u64>,
    migration_slot: Option<u64>,
) -> Opportunity {
    let symbol = symbol.into();
    let route = route.into();
    let gross = estimated_output_usdc - flash_capital_usdc;
    let structural = flash_capital_usdc * FLASH_LOAN_FEE_RATE
        + flash_capital_usdc * DEX_FEE_RATE_PER_SWAP * ROUND_TRIP_DEX_SWAPS;
    let pre_tip = gross - structural;
    let tip = if pre_tip > 0.0 { pre_tip * JITO_TIP_RATE_OF_PRE_TIP_NET } else { 0.0 };
    let final_net = pre_tip - tip;

    let min_by_liquidity = target_pool_reserve_usdc * params.min_flash_pct_pool_liquidity;
    let max_by_liquidity = target_pool_reserve_usdc * params.max_flash_pct_pool_liquidity;
    let (decision, reason) = if flash_capital_usdc < min_by_liquidity {
        (Decision::Drop, format!("flash capital {:.2} below 8% liquidity target {:.2}", flash_capital_usdc, min_by_liquidity))
    } else if flash_capital_usdc > max_by_liquidity {
        (Decision::Drop, format!("flash capital {:.2} exceeds 10% liquidity cap {:.2}", flash_capital_usdc, max_by_liquidity))
    } else if pre_tip <= 0.0 {
        (Decision::Drop, format!("pre-tip net not positive: {:.4}", pre_tip))
    } else if final_net < params.min_final_profit_usdc {
        (Decision::Drop, format!("final net {:.4} below floor {:.4}", final_net, params.min_final_profit_usdc))
    } else {
        (Decision::ProceedPaper, "approved by risk engine for paper execution".to_string())
    };

    Opportunity {
        id: Uuid::new_v4(), division, symbol, route,
        flash_capital_usdc, gross_profit_usdc: gross,
        structural_deductions_usdc: structural, pre_tip_net_usdc: pre_tip,
        jito_tip_usdc: tip, final_net_profit_usdc: final_net,
        decision, reason, observed_slot, migration_slot, landed_slot: observed_slot.map(|s| s + 1),
        created_at: Utc::now(),
    }
}
