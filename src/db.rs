use crate::model::{Opportunity, PaperTrade};
use anyhow::Context;
use chrono::Utc;
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Db { inner: Arc<Mutex<Connection>> }

impl Db {
    pub fn open(path: &str) -> anyhow::Result<Self> {
        let conn = Connection::open(path).with_context(|| format!("open sqlite {path}"))?;
        conn.execute_batch(include_str!("../migrations/001_init.sql"))?;
        Ok(Self { inner: Arc::new(Mutex::new(conn)) })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> { self.inner.lock().expect("db mutex poisoned") }

    pub fn ensure_wallet(&self, id: &str, label: &str) -> anyhow::Result<()> {
        let now = Utc::now().to_rfc3339();
        let conn = self.conn();
        conn.execute("INSERT OR IGNORE INTO paper_wallets(id,label,created_at) VALUES (?1,?2,?3)", params![id, label, now])?;
        conn.execute("INSERT OR IGNORE INTO balances(wallet_id,asset,amount,updated_at) VALUES (?1,'USDC',10000.0,?2)", params![id, now])?;
        conn.execute("INSERT OR IGNORE INTO balances(wallet_id,asset,amount,updated_at) VALUES (?1,'SOL',10.0,?2)", params![id, now])?;
        Ok(())
    }

    pub fn balance(&self, wallet_id: &str, asset: &str) -> anyhow::Result<f64> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT amount FROM balances WHERE wallet_id=?1 AND asset=?2")?;
        let amount = stmt.query_row(params![wallet_id, asset], |r| r.get(0)).unwrap_or(0.0);
        Ok(amount)
    }

    pub fn add_balance(&self, wallet_id: &str, asset: &str, delta: f64) -> anyhow::Result<()> {
        let now = Utc::now().to_rfc3339();
        let conn = self.conn();
        conn.execute(
            "INSERT INTO balances(wallet_id,asset,amount,updated_at) VALUES(?1,?2,?3,?4)
             ON CONFLICT(wallet_id,asset) DO UPDATE SET amount=amount+excluded.amount, updated_at=excluded.updated_at",
            params![wallet_id, asset, delta, now]
        )?;
        Ok(())
    }

    pub fn insert_event(&self, source: &str, event_type: &str, payload: &str) -> anyhow::Result<()> {
        let conn = self.conn();
        conn.execute("INSERT INTO raw_events(source,event_type,payload,observed_at) VALUES (?1,?2,?3,?4)",
            params![source, event_type, payload, Utc::now().to_rfc3339()])?;
        Ok(())
    }

    pub fn insert_opportunity(&self, o: &Opportunity) -> anyhow::Result<()> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO opportunities VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
            params![
                o.id.to_string(), o.division.to_string(), o.symbol, o.route, o.flash_capital_usdc,
                o.gross_profit_usdc, o.structural_deductions_usdc, o.pre_tip_net_usdc,
                o.jito_tip_usdc, o.final_net_profit_usdc, o.decision.to_string(), o.reason,
                o.observed_slot.map(|v| v as i64), o.migration_slot.map(|v| v as i64),
                o.landed_slot.map(|v| v as i64), o.created_at.to_rfc3339()
            ])?;
        Ok(())
    }

    pub fn insert_trade(&self, t: &PaperTrade) -> anyhow::Result<()> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO paper_trades VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![t.id.to_string(), t.opportunity_id.to_string(), t.wallet_id, t.status, t.division.to_string(),
                t.symbol, t.route, t.capital_usdc, t.expected_final_profit_usdc, t.realized_final_profit_usdc,
                t.jito_tip_usdc, t.opened_at.to_rfc3339(), t.closed_at.to_rfc3339(), t.notes])?;
        Ok(())
    }

    pub fn alert(&self, level: &str, msg: &str) -> anyhow::Result<()> {
        let conn = self.conn();
        conn.execute("INSERT INTO alerts(level,message,created_at) VALUES (?1,?2,?3)", params![level, msg, Utc::now().to_rfc3339()])?;
        Ok(())
    }

    pub fn latest_lines(&self) -> anyhow::Result<Vec<String>> {
        let conn = self.conn();
        let mut out = vec![];
        let mut stmt = conn.prepare("SELECT decision, division, symbol, final_net_profit_usdc, reason FROM opportunities ORDER BY created_at DESC LIMIT 8")?;
        let rows = stmt.query_map([], |r| Ok(format!("{} {} {} net=${:.2} — {}", r.get::<_,String>(0)?, r.get::<_,String>(1)?, r.get::<_,String>(2)?, r.get::<_,f64>(3)?, r.get::<_,String>(4)?)))?;
        for row in rows { out.push(row?); }
        Ok(out)
    }

    pub fn latest_alerts(&self, limit: usize) -> anyhow::Result<Vec<String>> {
        let conn = self.conn();
        let mut out = vec![];
        let mut stmt = conn.prepare("SELECT level, message, created_at FROM alerts ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map([limit as i64], |r| Ok(format!("[{}] {} — {}", r.get::<_,String>(0)?, r.get::<_,String>(2)?, r.get::<_,String>(1)?)))?;
        for row in rows { out.push(row?); }
        Ok(out)
    }

    pub fn overview(&self, hours: i64) -> anyhow::Result<String> {
        let conn = self.conn();
        let since = (Utc::now() - chrono::Duration::hours(hours)).to_rfc3339();
        let opps: i64 = conn.query_row("SELECT COUNT(*) FROM opportunities WHERE created_at >= ?1", params![since], |r| r.get(0)).unwrap_or(0);
        let trades: i64 = conn.query_row("SELECT COUNT(*) FROM paper_trades WHERE opened_at >= ?1", params![since], |r| r.get(0)).unwrap_or(0);
        let pnl: f64 = conn.query_row("SELECT COALESCE(SUM(realized_final_profit_usdc),0) FROM paper_trades WHERE opened_at >= ?1", params![since], |r| r.get(0)).unwrap_or(0.0);
        let drops: i64 = conn.query_row("SELECT COUNT(*) FROM opportunities WHERE decision='DROP' AND created_at >= ?1", params![since], |r| r.get(0)).unwrap_or(0);
        Ok(format!("{}h overview: opportunities={} paper_trades={} drops={} realized_pnl=${:.4}", hours, opps, trades, drops, pnl))
    }

}
