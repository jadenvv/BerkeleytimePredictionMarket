use alloy::{
    primitives::{utils::{format_units, parse_units}, Address, U256},
    providers::{DynProvider, Provider},
    sol,
};
use crate::msg::{ExecuteMsg, QueryMsg};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

sol! {
    #[sol(rpc)]
    contract Market {
        function fee() view returns (uint256); function collateral() view returns (address);
        function creator() view returns (address); function closesAt() view returns (uint64);
        function question() view returns (string); function funded() view returns (bool);
        function resolved() view returns (bool); function result() view returns (bool);
        function qYes() view returns (uint256); function qNo() view returns (uint256);
        function shares(address, bool) view returns (uint256);
        function quoteBuy(bool yes, uint256 amount) view returns (uint256); function quoteSell(bool yes, uint256 quantity) view returns (uint256);
        function buy(bool yes, uint256 amount, uint256 minShares, uint256 deadline);
        function sell(bool yes, uint256 quantity, uint256 minAmount, uint256 deadline);
        function resolve(bool yes); function redeem(bool yes);
    }
    #[sol(rpc)]
    contract Usdc {
        function balanceOf(address) view returns (uint256); function faucet();
        function allowance(address, address) view returns (uint256); function approve(address, uint256) returns (bool);
    }
}

pub struct Ctx { m: Market::MarketInstance<DynProvider>, p: DynProvider, me: Option<Address> }
impl Ctx {
    pub fn new(p: DynProvider, market: Address, me: Option<Address>) -> Self { Self { m: Market::new(market, p.clone()), p, me } }
    fn me(&self) -> Result<Address> { self.me.ok_or("set PRIVATE_KEY (or pass --address)".into()) }
    async fn usdc(&self) -> Result<Usdc::UsdcInstance<DynProvider>> { Ok(Usdc::new(self.m.collateral().call().await?, self.p.clone())) }
    async fn fee_on(&self, amount: U256) -> U256 {
        let bps = self.m.fee().call().await.unwrap_or_default();
        (amount * bps + U256::from(9999)) / U256::from(10000)
    }
}
fn usd(x: U256) -> String { format_units(x, 6).unwrap_or_default() }
fn parse6(s: &str) -> Result<U256> { Ok(parse_units(s, 6)?.into()) }
fn min_after(x: U256, bps: u64) -> U256 { x * U256::from(10_000 - bps.min(10_000)) / U256::from(10_000) }

// LMSR YES price = 1 / (1 + e^((qNo - qYes) / b)), with b = 100 shares (B = 100e18).
fn price_yes(q_yes: U256, q_no: U256) -> f64 {
    1.0 / (1.0 + ((f64::from(q_no) - f64::from(q_yes)) / 1e6 / 100.0).exp())
}
macro_rules! send {
    ($label:expr, $call:expr) => {{
        let r = $call.send().await?.get_receipt().await?;
        if !r.status() { return Err(format!("{} reverted: {}", $label, r.transaction_hash).into()); }
        println!("{}: ok in block {} https://sepolia.etherscan.io/tx/{}", $label, r.block_number.unwrap_or_default(), r.transaction_hash);
    }};
}

pub async fn query(c: &Ctx, msg: QueryMsg) -> Result<()> {
    let m = &c.m;
    match msg {
        QueryMsg::Info => {
            let (q_yes, q_no) = (m.qYes().call().await?, m.qNo().call().await?);
            let p = price_yes(q_yes, q_no);
            println!("{}\n  creator {}  closesAt {} (unix)", m.question().call().await?, m.creator().call().await?, m.closesAt().call().await?);
            let status = match (m.funded().call().await?, m.resolved().call().await?) {
                (_, true) => if m.result().call().await? { "resolved YES" } else { "resolved NO" },
                (true, _) => "funded", _ => "not funded",
            };
            let fee = m.fee().call().await.map(|f| format!("{f} bps")).unwrap_or("n/a (pre-fee deploy)".into());
            println!("  status {status}  fee {fee}\n  shares YES {}  NO {}", usd(q_yes), usd(q_no));
            println!("  price  YES ${p:.4}  NO ${:.4}", 1.0 - p);
        }
        QueryMsg::Position { address } => {
            let who = match address { Some(a) => a, None => c.me()? };
            let (y, n) = (m.shares(who, true).call().await?, m.shares(who, false).call().await?);
            println!("{who}\n  YES {}  NO {}  USDC {}", usd(y), usd(n), usd(c.usdc().await?.balanceOf(who).call().await?));
        }
        QueryMsg::QuoteBuy { side, usdc } => {
            let (amount, yes) = (parse6(&usdc)?, side.yes());
            println!("{usdc} USDC (+{} fee) -> {} {side:?} shares", usd(c.fee_on(amount).await), usd(m.quoteBuy(yes, amount).call().await?));
        }
        QueryMsg::QuoteSell { side, shares } => {
            let gross = m.quoteSell(side.yes(), parse6(&shares)?).call().await?;
            println!("{shares} {side:?} shares -> {} USDC (-{} fee)", usd(gross), usd(c.fee_on(gross).await));
        }
    }
    Ok(())
}
pub async fn execute(c: &Ctx, msg: ExecuteMsg) -> Result<()> {
    let (m, me) = (&c.m, c.me()?);
    let now = c.p.get_block(Default::default()).await?.ok_or("no block")?.header.timestamp;
    let deadline = U256::from(now + 300);
    match msg {
        ExecuteMsg::Faucet => send!("faucet", c.usdc().await?.faucet()),
        ExecuteMsg::Buy { side, usdc, slippage_bps } => {
            let open = m.funded().call().await? && !m.resolved().call().await? && now < m.closesAt().call().await?;
            if !open { return Err("market is not open for trading (unfunded, closed, or resolved)".into()); }
            let amount = parse6(&usdc)?;
            let quote = m.quoteBuy(side.yes(), amount).call().await?;
            let total = amount + c.fee_on(amount).await;
            let token = c.usdc().await?;
            if token.allowance(me, *m.address()).call().await? < total {
                send!("approve", token.approve(*m.address(), total));
            }
            println!("buying ~{} {side:?} shares for {} USDC", usd(quote), usd(total));
            send!("buy", m.buy(side.yes(), amount, min_after(quote, slippage_bps), deadline));
        }
        ExecuteMsg::Sell { side, shares, slippage_bps } => {
            let qty = parse6(&shares)?;
            let gross = m.quoteSell(side.yes(), qty).call().await?;
            let net = gross - c.fee_on(gross).await;
            println!("selling {shares} {side:?} shares for ~{} USDC", usd(net));
            send!("sell", m.sell(side.yes(), qty, min_after(net, slippage_bps), deadline));
        }
        ExecuteMsg::Redeem { side } => send!("redeem", m.redeem(side.yes())),
        ExecuteMsg::Resolve { side } => send!("resolve", m.resolve(side.yes())),
    }
    Ok(())
}
