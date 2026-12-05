use alloy::primitives::Address;
use clap::{Subcommand, ValueEnum};

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum Side { Yes, No }
impl Side { pub fn yes(self) -> bool { matches!(self, Side::Yes) } }

#[derive(Subcommand, Debug)]
pub enum QueryMsg {
    Info,
    Position { #[arg(long)] address: Option<Address> },
    QuoteBuy { side: Side, usdc: String },
    QuoteSell { side: Side, shares: String },
}

#[derive(Subcommand, Debug)]
pub enum ExecuteMsg {
    Faucet,
    Buy { side: Side, usdc: String, #[arg(long, default_value_t = 100)] slippage_bps: u64 },
    Sell { side: Side, shares: String, #[arg(long, default_value_t = 100)] slippage_bps: u64 },
    Redeem { side: Side },
    Resolve { side: Side },
}
