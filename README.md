# Dual-MEV Paper Bot (Rust)

Rust **paper-trading research bot** for cross-DEX and pump.fun migration monitoring.

## Corrections implemented

- Flash loan sizing is now **8%-10% of live target pool liquidity/reserves**, not a fixed cap.
  - Example: `$100,000` pool liquidity => `$8,000-$10,000` paper flash capital.
- Default mode is `public_live`: **free/public RPC and WebSocket only**.
- Default mode creates **zero fake opportunities**. It records live feed events and waits for real quote/reserve adapters. Fake random data exists only behind `mode="demo"` for UI testing and is marked invalid for performance.
- Telegram has hourly and daily overview alerts.
- TUI dashboard is upgraded with color panels, logs, metrics, wallet, overview, and rejection gauge.

## Included

- Telegram controls and alerts
- Hourly overview alert
- Daily overview alert
- Color TUI command center
- SQLite database/audit trail
- Paper wallet
- Fee/rejection math
- PumpPortal public WebSocket listener
- Public/free Solana RPC endpoint config
- Live execution/Jito submission intentionally disabled

## Public/free data policy

This project is configured for free/public endpoints only:

```toml
[feeds]
mode = "public_live"
pumpportal_ws = "wss://pumpportal.fun/api/data"
solana_rpc_endpoints = [
  "https://api.mainnet-beta.solana.com",
  "https://solana-api.projectserum.com"
]
```

You can add a free Helius key as backup, but paid Geyser/shredstream is not required for this paper phase.

## Flash sizing rule

```text
min_flash = live_pool_liquidity_usdc * 0.08
max_flash = live_pool_liquidity_usdc * 0.10
```

Example:

```text
Pool liquidity: $100,000
Paper flash range: $8,000-$10,000
```

## Fee model

```text
Gross Profit = Estimated Output - Flash Loan Capital
Structural Deductions = Flash Loan Fee (0.05%) + DEX Fees (0.3% * 2)
Pre-Tip Net = Gross Profit - Structural Deductions
Jito Tip = 25% * Pre-Tip Net
Final Net Profit = Pre-Tip Net - Jito Tip
DROP if Final Net Profit < min_final_profit_usdc
```

## Telegram commands

- `/status`
- `/pause`
- `/resume`
- `/balance`
- `/opps`
- `/logs`
- `/overview` - last 1 hour
- `/day` - last 24 hours
- `/set_min_profit 12.5`
- `/panic`

## Run

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev
curl https://sh.rustup.rs -sSf | sh
source ~/.cargo/env

cd dual_mev_paper_bot
cp config.example.toml config.toml
cargo run --release -- --config config.toml
```

Without TUI:

```bash
cargo run --release -- --config config.toml --no-tui
```

## Telegram setup

Edit `config.toml`:

```toml
[telegram]
enabled = true
token = "YOUR_BOT_TOKEN"
allowed_chat_ids = [123456789]
hourly_alerts = true
daily_overview = true
```

## Honesty rule: no fake paper PnL

In `public_live` mode the bot refuses to invent:

- liquidity
- pool reserves
- token price
- route output
- arbitrage edge
- final PnL

If a real quote/reserve adapter is missing, it logs live events but does not paper-trade. This prevents false confidence.

`mode="demo"` is only for checking the TUI/Telegram/database pipeline.
