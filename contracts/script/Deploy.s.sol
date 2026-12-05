// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Script, console} from "forge-std/Script.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Market} from "../src/Market.sol";
import {MockUSDC} from "../src/MockUSDC.sol";

/// Deploys a funded Market (and MockUSDC unless COLLATERAL is set).
///
/// Env (all optional):
///   COLLATERAL     existing six-decimal token; a new MockUSDC is deployed if unset
///   QUESTION       market question (default below)
///   DURATION_DAYS  days until trading closes (default 30)
///   FEE_BPS        trading fee in basis points, max 1000 (default 100 = 1%)
///   FUND           fund the LMSR subsidy from the deployer (default true)
///
/// forge script script/Deploy.s.sol --rpc-url $RPC_URL --account deployer --broadcast --verify
contract Deploy is Script {
    function run() external returns (Market market, address collateral) {
        collateral = vm.envOr("COLLATERAL", address(0));
        string memory question =
            vm.envOr("QUESTION", string("Will the CS 61A Fall 2026 average GPA be above 3.3?"));
        uint256 durationDays = vm.envOr("DURATION_DAYS", uint256(30));
        uint256 feeBps = vm.envOr("FEE_BPS", uint256(100));
        bool fund = vm.envOr("FUND", true);

        vm.startBroadcast();
        address deployer = msg.sender;

        if (collateral == address(0)) collateral = address(new MockUSDC());

        uint64 closesAt = uint64(block.timestamp + durationDays * 1 days);
        market = new Market(IERC20(collateral), closesAt, question, feeBps);

        if (fund) {
            uint256 subsidy = market.SUBSIDY();
            if (IERC20(collateral).balanceOf(deployer) < subsidy) MockUSDC(collateral).faucet();
            IERC20(collateral).approve(address(market), subsidy);
            market.fund();
        }
        vm.stopBroadcast();

        console.log("Collateral:", collateral);
        console.log("Market:    ", address(market));
        console.log("Closes at: ", closesAt);
        console.log("Start block (use for NEXT_PUBLIC_MARKET_START_BLOCK):", block.number);
    }
}
