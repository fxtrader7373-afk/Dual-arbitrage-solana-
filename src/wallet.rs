use crate::db::Db;

pub const PAPER_WALLET_ID: &str = "paper-wallet-main";

pub fn init(db: &Db) -> anyhow::Result<()> {
    db.ensure_wallet(PAPER_WALLET_ID, "Main Paper Wallet")
}
