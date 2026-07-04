PRAGMA journal_mode=WAL;
PRAGMA foreign_keys=ON;

CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS paper_wallets (
  id TEXT PRIMARY KEY,
  label TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS balances (
  wallet_id TEXT NOT NULL,
  asset TEXT NOT NULL,
  amount REAL NOT NULL,
  updated_at TEXT NOT NULL,
  PRIMARY KEY(wallet_id, asset),
  FOREIGN KEY(wallet_id) REFERENCES paper_wallets(id)
);

CREATE TABLE IF NOT EXISTS raw_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  source TEXT NOT NULL,
  event_type TEXT NOT NULL,
  payload TEXT NOT NULL,
  observed_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS opportunities (
  id TEXT PRIMARY KEY,
  division TEXT NOT NULL,
  symbol TEXT NOT NULL,
  route TEXT NOT NULL,
  flash_capital_usdc REAL NOT NULL,
  gross_profit_usdc REAL NOT NULL,
  structural_deductions_usdc REAL NOT NULL,
  pre_tip_net_usdc REAL NOT NULL,
  jito_tip_usdc REAL NOT NULL,
  final_net_profit_usdc REAL NOT NULL,
  decision TEXT NOT NULL,
  reason TEXT NOT NULL,
  observed_slot INTEGER,
  migration_slot INTEGER,
  landed_slot INTEGER,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS paper_trades (
  id TEXT PRIMARY KEY,
  opportunity_id TEXT NOT NULL,
  wallet_id TEXT NOT NULL,
  status TEXT NOT NULL,
  division TEXT NOT NULL,
  symbol TEXT NOT NULL,
  route TEXT NOT NULL,
  capital_usdc REAL NOT NULL,
  expected_final_profit_usdc REAL NOT NULL,
  realized_final_profit_usdc REAL NOT NULL,
  jito_tip_usdc REAL NOT NULL,
  opened_at TEXT NOT NULL,
  closed_at TEXT NOT NULL,
  notes TEXT NOT NULL,
  FOREIGN KEY(opportunity_id) REFERENCES opportunities(id),
  FOREIGN KEY(wallet_id) REFERENCES paper_wallets(id)
);

CREATE TABLE IF NOT EXISTS alerts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  level TEXT NOT NULL,
  message TEXT NOT NULL,
  created_at TEXT NOT NULL
);
