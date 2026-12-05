# Berkeleytime Markets

A decentralized prediction market for UC Berkeley course data, such as grade distributions, enrollment counts and waitlists, with a Kalshi-style trading interface.

## Final project: what we added and why

Project 1 was a prediction market for Berkeley course outcomes: students buy YES or NO on questions like "Will Data 8 fill up before enrollment Phase 2?", and the price becomes a live, crowd-sourced probability. [Berkeleytime](https://berkeleytime.com) shows what happened in past semesters. This market shows what students expect now. For the final project we built on that deployed Solidity contract in two ways: a **Rust companion CLI** and a **hardened, verified redeployment**.

### Why we built a Rust CLI

The website works for one trader clicking through a single trade. It doesn't work for the people who operate a market:

- **Creators have to resolve markets.** After trading closes, the creator calls `resolve` from the creator wallet. Doing that in a browser means opening the site, connecting the right wallet and clicking through popups. Using the CLI, it's one command that can be scripted.
- **Testing and debugging needed a second client.** When a trade failed in the browser, we couldn't tell whether the problem was the contract, the RPC or the frontend. The CLI talks to the same contract without any web code, so it gives an independent check of the on-chain state and quotes.
- **Power users want speed.** Checking a price, quoting a trade or reading a position takes seconds in a terminal and needs no wallet unless you send a transaction.

### What it provides

`market-cli` (in [`cli/`](cli/)) is written in Rust with [alloy](https://alloy.rs) and clap. It calls the live Sepolia `Market` contract directly:

- **Read-only commands:** market info (question, status, fee, YES/NO price), any address's position, and buy/sell quotes that include the fee.
- **Transactions:** claim test USDC from the faucet, buy, sell, redeem and resolve.
- **Safety checks before signing:**
  - `buy` refuses if the market is unfunded, closed or resolved.
  - It approves USDC only when the current allowance is too low.
  - Each trade gets a slippage limit (`--slippage-bps`, 1% by default) and a 5-minute deadline, so a price move can't fill you at a worse price than quoted.
- **Rust's type checking.** alloy's `sol!` macro generates typed bindings from the contract's ABI. A wrong argument type or a misspelled function fails at compile time instead of as a reverted transaction.

### Improvements to the contract and deployment

- **Trading fee:** a 1% fee (configurable up to 10%) on buys and sells. The creator can withdraw it with the surplus after resolution, which pays them back for funding the market. The site and the CLI both include it in their quotes.
- **Limits:** buys are capped at 25 USDC per trade and each side at 1,000 shares, which bounds the creator's risk on a small market.
- **One-command deploy:** [`contracts/script/Deploy.s.sol`](contracts/script/Deploy.s.sol) deploys the test USDC and the market, funds the subsidy and verifies both contracts. See [Deploy from scratch](#deploy-from-scratch).
- **Verified and live:** the contracts' source code is verified on Sourcify and Blockscout, and the site runs on Vercel against them.

## Live demo

**Live site:** https://berkeleytime-prediction-market.vercel.app · **Video walkthrough:** [Google Drive](https://drive.google.com/file/d/1fISNM104qjl3Xz-cnIHwEUJ8NCvx1ZUd/view?usp=sharing)

In the recording, a MetaMask wallet connects to the live site, [approves test USDC](https://sepolia.etherscan.io/tx/0xe15e5aaa931821baeacb67c4d72b59582bcccd5bb162244f149d3a9834ac9b48) and [buys 19.09 YES shares for 10 USDC](https://sepolia.etherscan.io/tx/0xf0de3c11ad8c3ec7a3161c71b6a7bcad61e746e7b605b732deb0709f819e5694). These are real Sepolia transactions. The buy went through MetaMask's smart-account delegation, so it appears on Etherscan as a `redeemDelegations` call that emits the market's `Traded` event.

### Deployed contracts (Ethereum Sepolia, chain 11155111)

| Contract | Address | Explorer | Verified source |
|----------|---------|----------|-----------------|
| `Market` | `0xB0991002f4b4ebA8634Ad56feF6Af9959085b2F7` | [Etherscan](https://sepolia.etherscan.io/address/0xB0991002f4b4ebA8634Ad56feF6Af9959085b2F7) | [Blockscout](https://eth-sepolia.blockscout.com/address/0xB0991002f4b4ebA8634Ad56feF6Af9959085b2F7?tab=contract) · [Sourcify](https://repo.sourcify.dev/11155111/0xB0991002f4b4ebA8634Ad56feF6Af9959085b2F7) |
| `MockUSDC` | `0xaEb54E5ae0E274D44a8B1EA47cAc9da24967e93f` | [Etherscan](https://sepolia.etherscan.io/address/0xaEb54E5ae0E274D44a8B1EA47cAc9da24967e93f) | [Blockscout](https://eth-sepolia.blockscout.com/address/0xaEb54E5ae0E274D44a8B1EA47cAc9da24967e93f?tab=contract) · [Sourcify](https://repo.sourcify.dev/11155111/0xaEb54E5ae0E274D44a8B1EA47cAc9da24967e93f) |

The live market asks *"Will the CS 61A Fall 2026 average GPA be above 3.3?"* It charges a 1% fee and trading closes Jan 4, 2027. It was deployed and funded with [`script/Deploy.s.sol`](contracts/script/Deploy.s.sol) ([deploy tx](https://sepolia.etherscan.io/tx/0x07a71fc781808fec5e722a88adb2ea2e32c1ab6dfedd3e4d0f67b897cc773a88), [fund tx](https://sepolia.etherscan.io/tx/0x3c40859d909f20a6312085974bf3fa8fce14c41bbd25c164e810d498e0368623)). All addresses and blocks are in [`deployments/sepolia.json`](deployments/sepolia.json).

### Try it

1. Get Sepolia ETH from a faucet (for example, [Google Cloud's](https://cloud.google.com/application/web3/faucet/ethereum/sepolia)).
2. Open the [live site](https://berkeleytime-prediction-market.vercel.app) and connect a wallet on Ethereum Sepolia.
3. On **Portfolio**, claim 1,000 test USDC from the faucet.
4. Open the market, choose YES or NO, enter an amount and confirm the approval and trade in your wallet.
5. Check your trade on the [market's Etherscan page](https://sepolia.etherscan.io/address/0xB0991002f4b4ebA8634Ad56feF6Af9959085b2F7). It appears as a `buy` call with a `Traded` event.

### Full lifecycle on testnet

An earlier `Market` deployment, from before the fee was added, ran through every step of a market's life on Sepolia (Nov 17, 2026):

| Step | What happens | Transaction |
|------|--------------|-------------|
| 1 | Claim 1,000 test USDC from the `MockUSDC` faucet | [`0xd75dd7fb…`](https://sepolia.etherscan.io/tx/0xd75dd7fba1e2e1400b2aadcdb3d51b5f750544086dc2375d6fa9d293233894c8) |
| 2 | Approve the market to spend USDC | [`0x8bca3eb3…`](https://sepolia.etherscan.io/tx/0x8bca3eb37e2455411ae5a22f12f6b489ec95ccfb7209bb997a25419cd1680a3a) |
| 3 | Creator funds the LMSR subsidy (`fund`) | [`0x45821e45…`](https://sepolia.etherscan.io/tx/0x45821e45a644f1e0e53ffba2abca1cbf0b0702afc8551a161b940d11844cc02e) |
| 4 | Buy shares (`buy`) | [`0x55610571…`](https://sepolia.etherscan.io/tx/0x556105719db134f692b434bc3e080216bb8f57ffbf8fc1ad319e5d0487c09dcb) |
| 5 | Creator resolves the market (`resolve`) | [`0x8e519928…`](https://sepolia.etherscan.io/tx/0x8e519928dc4e7f0967cdcb5a8b05e60064ca7749f3e703014d4113f974d82119) |
| 6 | Creator withdraws surplus (`withdrawSurplus`) | [`0x7bb2caa6…`](https://sepolia.etherscan.io/tx/0x7bb2caa6928f6f8549f5c90c092967a0b9125cb4a4310b2de05a42a23722fb68) |
| 7 | Holder redeems winning shares for USDC (`redeem`) | [`0xfd4daf39…`](https://sepolia.etherscan.io/tx/0xfd4daf39e2316469440c613be4b30018244988d24e4ab22ca492b3030a102e46) |

## About

Berkeleytime Markets lets students bet on questions about Berkeley courses. Examples: "Will the CS 61A Fall 2026 average GPA be above 3.3?" or "Will Data 8 fill up before Phase 2?" Each question becomes a market where traders buy and sell YES and NO shares. A share pays out $1 in USDC if its side turns out to be correct, so a share's price is the market's estimate of how likely that outcome is. A YES share trading at 72¢ means traders think there is about a 72% chance it happens.

Prices come from a **Logarithmic Market Scoring Rule (LMSR)** automated market maker instead of an order book. That means there is always a counterparty, even in a small market with only a few traders, and each trade moves the price smoothly according to how much was bought or sold. Anyone can create a market. The creator puts up a small liquidity subsidy, which is the market maker's maximum possible loss (`b · ln 2` USDC per outcome).

The current contract lets the **market creator choose the final YES or NO result** after trading closes. Winning shares can then be redeemed for USDC. There is no oracle or dispute process: traders must trust the creator. The frontend targets **Ethereum Sepolia** and six-decimal test USDC.

The project has two parts: a **Next.js frontend** (RainbowKit, wagmi and ethers.js for wallets, and Recharts for price history) and **Solidity contracts** built with Foundry. The frontend connects to one configured, existing `Market` contract on Ethereum Sepolia (chain ID **11155111**).

> **Status:** `Market.sol` supports funding, buying, selling, creator resolution, redemption and surplus withdrawal. These actions are connected to the UI. Balances, positions, price history and activity come from the configured contract. There are no seeded markets, simulated balances or demo wallets. The live deployment is listed under [Live demo](#live-demo); `contracts/script/Deploy.s.sol` deploys a new one.

## Run it

```bash
npm install
npm run dev
```

Configure an existing contract as described below, then open http://localhost:3000 and connect an Ethereum Sepolia wallet. Until a contract is configured, the app shows a configuration message and no markets.

### Connect an existing contract

Copy `.env.example` to `.env.local`, then set:

```dotenv
NEXT_PUBLIC_MARKET_ADDRESS=0x...existing_Market_address
NEXT_PUBLIC_MARKET_START_BLOCK=12345678
NEXT_PUBLIC_RPC_URL=https://ethereum-sepolia-rpc.publicnode.com
```

Use the contract's actual deployment block so the UI can reconstruct complete trade history. Restart the dev server (or rebuild for production) after changing these public settings. Use an RPC endpoint that permits browser requests and historical log reads. Never put private keys in `NEXT_PUBLIC_*` variables.

Public Sepolia deployment addresses, deployment blocks and creation transactions are recorded in [`deployments/sepolia.json`](deployments/sepolia.json).

Connect a browser wallet on Ethereum Sepolia with test ETH for gas. The UI discovers the collateral address from the contract. If it is `MockUSDC`, the portfolio offers its daily test-USDC faucet. The creator first funds the market with **69.314719 USDC**; the UI requests a token approval when needed and waits for each transaction receipt. Traders can buy or sell with a minimum output of 99% of the displayed contract quote and a two-minute deadline.

After closing, the creator can resolve YES or NO from the market page. Holders can redeem winning shares or clear losing shares, and the creator can withdraw surplus without taking collateral reserved for winners. The current contract has no factory, so market creation is not available in the UI. This setup neither deploys a contract nor changes an existing one automatically.

The app always uses Ethereum Sepolia. Missing configuration or RPC failures are displayed without substituting sample data. The old `NEXT_PUBLIC_PROTOCOL` selector is no longer used, and any saved demo state is cleared from this app’s browser storage.

## Deploy from scratch

You need [Foundry](https://getfoundry.sh), Node 20+, a Sepolia wallet with test ETH (from any Sepolia faucet), and a free [Etherscan API key](https://etherscan.io/myapikey) for verification.

**1. Install and test the contracts**

```bash
cd contracts
npm install
forge test
```

**2. Import the deployer key into an encrypted keystore.** This keeps the key out of `.env` files and shell history.

```bash
cast wallet import deployer --interactive   # paste the private key, choose a password
```

**3. Deploy, fund and verify.** [`script/Deploy.s.sol`](contracts/script/Deploy.s.sol) deploys `MockUSDC`, deploys a `Market`, claims test USDC from the faucet, funds the 69.314719 USDC subsidy, and verifies both contracts on Etherscan.

```bash
export RPC_URL=https://ethereum-sepolia-rpc.publicnode.com
export ETHERSCAN_API_KEY=your-key
export QUESTION="Will the CS 61A Fall 2026 average GPA be above 3.3?"   # optional
export DURATION_DAYS=30   # optional, trading closes after this many days
export FEE_BPS=100        # optional, 1% fee (max 1000)
# export COLLATERAL=0x... # optional, reuse an existing MockUSDC instead of deploying one

forge script script/Deploy.s.sol --rpc-url $RPC_URL --account deployer --broadcast --verify
```

The script prints the `Market` address, the collateral address and the start block. The full transaction list is saved to `contracts/broadcast/`. If verification times out, run it again later:

```bash
forge verify-contract <MARKET_ADDRESS> src/Market.sol:Market --chain sepolia --watch \
  --constructor-args $(cast abi-encode "constructor(address,uint64,string,uint256)" <COLLATERAL> <CLOSES_AT> "<QUESTION>" <FEE_BPS>)
```

Record the new addresses and blocks in [`deployments/sepolia.json`](deployments/sepolia.json).

**4. Run the frontend against it**

```bash
cd ..
cp .env.example .env.local   # then set NEXT_PUBLIC_MARKET_ADDRESS and NEXT_PUBLIC_MARKET_START_BLOCK
npm install
npm run dev
```

**5. Host it on Vercel**

```bash
npm i -g vercel
vercel login
vercel link
vercel env add NEXT_PUBLIC_MARKET_ADDRESS production
vercel env add NEXT_PUBLIC_MARKET_START_BLOCK production
vercel env add NEXT_PUBLIC_RPC_URL production
vercel env add NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID production   # optional
vercel --prod
```

`NEXT_PUBLIC_*` values are compiled into the build, so run `vercel --prod` again after changing any of them. You can also import the GitHub repo in the Vercel dashboard and set the same environment variables there.

## Rust CLI

```bash
cd cli
cp .env.example .env      # set PRIVATE_KEY only if you will send transactions
cargo build --release
B=./target/release/market-cli

$B query info                         # question, status, fee, prices
$B query position --address 0x...     # YES/NO shares and USDC balance
$B query quote-buy yes 10             # shares you would get for 10 USDC
$B query quote-sell no 5              # USDC you would get for 5 NO shares

$B execute faucet                     # claim 1,000 test USDC
$B execute buy yes 10                 # approves if needed, then buys
$B execute sell yes 5 --slippage-bps 50
$B execute resolve yes                # creator only, after close
$B execute redeem yes                 # after resolution
```

Every setting can be passed as a flag or an environment variable: `--rpc-url`/`RPC_URL`, `--market`/`MARKET_ADDRESS` and `--private-key`/`PRIVATE_KEY`. Without a private key, only `query` commands work.

### Checks

```bash
npm run lint
npm run build
npm test                 # ABI compatibility and adapter lifecycle against a fake RPC
npx playwright install chromium  # once, if needed
npm run test:e2e         # browser lifecycle against the same fake RPC
forge test --root contracts
```

The UI tests do not deploy contracts or submit public-network transactions. They validate wallet requests, receipts and screen updates against a deterministic JSON-RPC fixture; Foundry separately tests the Solidity behavior. A real wallet/contract smoke test still requires an existing deployment and its configuration.

### Contracts

```bash
cd contracts
npm install        # OpenZeppelin + Solady
forge test -vv
```

### Wallets (RainbowKit + ethers.js)

- **RainbowKit** provides the connect modal, themed to match the site. The navbar button is a `ConnectButton.Custom`, so it keeps the Kalshi-style look.
- **ethers.js** uses the same connection through `src/lib/ethers.ts` (`useEthersProvider`, `useEthersSigner`). The wallet menu reads your Ethereum Sepolia ETH balance with it, and the on-chain protocol uses the signer for contract transactions.
- **WalletConnect** (mobile wallets and QR codes) needs a free project ID from https://cloud.reown.com:

  ```bash
  NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID=your-id
  ```

  Add that setting to `.env.local`. Without it, the connect modal lists browser-extension wallets and Coinbase Wallet.

## How it works

- **Markets:** The UI displays one binary YES/NO market at the configured address.
- **Pricing:** Each outcome has its own LMSR market maker (`src/lib/lmsr.ts`, ported to `contracts/src/LMSRMath.sol`). A share pays $1 USDC if it is correct, so price = probability.
- **Funding:** The creator deposits the contract's fixed `SUBSIDY` before trading opens. Creating additional contracts is separate from this UI.
- **Resolution:** The creator calls `resolve` after closing. Holders call `redeem`, and the creator can call `withdrawSurplus` after resolution.

## Layout

```
src/
  lib/
    lmsr.ts             LMSR math (the reference for LMSRMath.sol)
    types.ts            Market / outcome / position / trade types
    wagmi.ts            Wallet config (RainbowKit wallets, Ethereum Sepolia)
    ethers.ts           ethers.js provider/signer adapters over wagmi
    protocol/
      types.ts          `Protocol` interface: the boundary between the UI and the contracts
      positions.ts      Position valuation from contract quantities and results
      onchain.ts        Existing Market contract, receipts and event history
      contracts.ts      Market and collateral ABIs
      config.ts         Public contract/RPC configuration
      index.ts          Active protocol instance + React hooks
  components/           Navbar, WalletButton, MarketCard, PriceChart, TradePanel
  app/                  /, /markets/[id], /portfolio, /create
contracts/
  src/                  Market.sol, MockUSDC.sol, LMSRMath.sol
  test/                 Foundry tests
  script/               Deploy.s.sol (deploy + fund + verify)
cli/
  src/main.rs           Rust CLI entry point (clap)
  src/msg.rs            query / execute subcommands
  src/contract.rs       alloy sol! bindings and contract calls
```

## Roadmap

The current scope is one creator-resolved binary contract, with shares held in the contract's internal balances. Multi-market discovery/creation and independent resolution would require additional contract design. The UI currently replays paginated contract events on refresh; a larger deployment may need an indexer or persistent log cache.
