//! # 练习 8 演示：在本地链上发送一笔转账
//!
//! 学什么：把练习 3（签名）和练习 7（读节点）接起来——查询状态、签名、广播、等回执。
//!
//! 运行：先在另一个终端运行 `anvil`，再运行
//! `cargo run -p ex08-eth-send-tx --example demo`
//!
//! 可选环境变量：`RPC_URL`（默认 `http://127.0.0.1:8545`）。
//! 私钥使用 Hardhat / Anvil 公开测试账户 #0（全世界公开，切勿存入真实资产）。

use ex07_eth_rpc::Client;
use ex08_eth_send_tx::{send_transfer, wait_for_receipt};
use std::time::Duration;

/// 1 ETH = 10¹⁸ wei。
const ONE_ETH: u128 = 1_000_000_000_000_000_000;

/// Hardhat / Anvil 公开测试账户 #0 的私钥字节（演示用，不打印）。
fn key_0() -> [u8; 32] {
    hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
        .expect("固定十六进制")
        .try_into()
        .expect("32 字节")
}

/// 公开测试账户 #0 地址（发送方）。
fn account_0() -> [u8; 20] {
    hex::decode("f39Fd6e51aad88F6F4ce6aB8827279cffFb92266")
        .expect("固定十六进制")
        .try_into()
        .expect("20 字节")
}

/// 公开测试账户 #1 地址（接收方）。
fn account_1() -> [u8; 20] {
    hex::decode("70997970C51812dc3A010C7d01b50e0d17dc79C8")
        .expect("固定十六进制")
        .try_into()
        .expect("20 字节")
}

/// 把 wei 换算成带 18 位小数的 ETH 文本（整数运算，避免浮点误差）。
fn format_eth(wei: u128) -> String {
    let unit = 10u128.pow(18);
    format!("{}.{:018}", wei / unit, wei % unit)
}

/// 演示入口：账户 #0 → 账户 #1 转 1 ETH，打印哈希、回执与余额变化。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".into());
    let client = Client::new(&url);
    println!("节点      {url}");
    println!("链 ID     {}", client.chain_id()?);

    let sender = account_0();
    let receiver = account_1();
    let before_sender = client.get_balance(&sender)?;
    let before_receiver = client.get_balance(&receiver)?;
    println!("发送方余额（前）  {}", format_eth(before_sender));
    println!("接收方余额（前）  {}", format_eth(before_receiver));

    // 私钥只在本地签名，绝不打印；发给节点的只有签名后的原始交易
    let hash = send_transfer(&client, &key_0(), &receiver, ONE_ETH)?;
    println!("交易哈希          0x{}", hex::encode(hash));

    // Anvil 收到交易立即出块；真实网络通常要等十几秒
    let receipt = wait_for_receipt(&client, &hash, Duration::from_secs(30))?;
    println!(
        "回执              成功={}  区块={}  gasUsed={}  实际 Gas 价格={} wei",
        receipt.success, receipt.block_number, receipt.gas_used, receipt.effective_gas_price
    );
    let fee = receipt.gas_used as u128 * receipt.effective_gas_price;
    println!("手续费            {} wei = {} ETH", fee, format_eth(fee));

    let after_sender = client.get_balance(&sender)?;
    let after_receiver = client.get_balance(&receiver)?;
    println!("发送方余额（后）  {}", format_eth(after_sender));
    println!("接收方余额（后）  {}", format_eth(after_receiver));
    println!(
        "核对              接收方 +1 ETH；发送方 −1 ETH − 手续费 = {}",
        after_sender == before_sender - ONE_ETH - fee
            && after_receiver == before_receiver + ONE_ETH
    );
    Ok(())
}
