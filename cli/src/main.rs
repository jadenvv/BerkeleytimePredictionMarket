mod contract;
mod msg;
use alloy::{network::EthereumWallet, primitives::Address, providers::{Provider, ProviderBuilder}};
use alloy::{signers::local::PrivateKeySigner, transports::http::reqwest::Url};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(long, env = "RPC_URL", default_value = "https://ethereum-sepolia-rpc.publicnode.com", global = true)]
    rpc_url: Url,
    #[arg(long, env = "MARKET_ADDRESS", global = true)]
    market: Option<Address>,
    #[arg(long, env = "PRIVATE_KEY", hide_env_values = true, global = true)]
    private_key: Option<PrivateKeySigner>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(subcommand)]
    Query(msg::QueryMsg),
    
    #[command(subcommand)]
    Execute(msg::ExecuteMsg),
}

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    if let Err(e) = run(Cli::parse()).await { eprintln!("error: {e}"); std::process::exit(1); }
}

async fn run(cli: Cli) -> contract::Result<()> {
    let market = cli.market.ok_or("set MARKET_ADDRESS or pass --market 0x...")?;
    let me = cli.private_key.as_ref().map(|k| k.address());
    let provider = match cli.private_key {
        Some(key) => ProviderBuilder::new().wallet(EthereumWallet::from(key)).connect_http(cli.rpc_url).erased(),
        None => ProviderBuilder::new().connect_http(cli.rpc_url).erased(),
    };
    if provider.get_code_at(market).await?.is_empty() { return Err(format!("no contract at {market} on this RPC's chain").into()); }
    let ctx = contract::Ctx::new(provider, market, me);
    match cli.command {
        Command::Query(msg) => contract::query(&ctx, msg).await,
        Command::Execute(msg) => contract::execute(&ctx, msg).await,
    }
}
