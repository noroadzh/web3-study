//! # 练习 9 演示：扫描一笔原生币付款并看确认数
//!
//! 学什么：付款上链后如何被程序发现，以及确认数如何随出块增加。
//!
//! 运行：先在另一个终端运行 `anvil`，再运行
//! `cargo run -p ex09-eth-payment-watch --example demo`
//!
//! 可选：`RPC_URL`（默认 `http://127.0.0.1:8545`）。不打印私钥。
//!
//! 说明：演示自己构造并广播转账（与练习 8 相同流程），避免示例单独拉高 library 依赖。

use ex03_eth_transaction::Eip1559Tx;
use ex07_eth_rpc::{address_hex, value_as_quantity, Client};
use ex09_eth_payment_watch::{confirmations, is_confirmed, scan_native_payments, Asset};
use serde_json::json;
use std::time::Duration;

/// 1 ETH。
const ONE_ETH: u128 = 1_000_000_000_000_000_000;

/// Hardhat 账户 #0 私钥（演示用，不打印）。
fn key_0() -> [u8; 32] {
    hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
        .expect("固定十六进制")
        .try_into()
        .expect("32 字节")
}

/// 账户 #0。
fn account_0() -> [u8; 20] {
    hex::decode("f39Fd6e51aad88F6F4ce6aB8827279cffFb92266")
        .expect("固定十六进制")
        .try_into()
        .expect("20 字节")
}

/// 账户 #1（收款方）。
fn account_1() -> [u8; 20] {
    hex::decode("70997970C51812dc3A010C7d01b50e0d17dc79C8")
        .expect("固定十六进制")
        .try_into()
        .expect("20 字节")
}

/// 本地构造、签名、广播一笔 EIP-1559 转账，返回交易哈希。
fn send_one_eth(client: &Client) -> Result<[u8; 32], Box<dyn std::error::Error>> {
    let from = account_0();
    let nonce = client.get_transaction_count(&from, "pending")?;
    let latest = client.call("eth_getBlockByNumber", json!(["latest", false]))?;
    let base_fee = value_as_quantity(&latest["baseFeePerGas"])?;
    let priority = value_as_quantity(&client.call("eth_maxPriorityFeePerGas", json!([]))?)?;
    let tx = Eip1559Tx {
        chain_id: client.chain_id()?,
        nonce,
        max_priority_fee_per_gas: priority,
        max_fee_per_gas: 2 * base_fee + priority,
        gas_limit: 21_000,
        to: Some(account_1()),
        value: ONE_ETH,
        data: vec![],
    };
    let raw = tx.sign(&key_0())?;
    let local = ex03_eth_transaction::tx_hash(&raw);
    let returned = client.call(
        "eth_sendRawTransaction",
        json!([format!("0x{}", hex::encode(&raw))]),
    )?;
    let returned = returned.as_str().ok_or("交易哈希不是字符串")?;
    if returned.to_lowercase() != format!("0x{}", hex::encode(local)) {
        return Err("哈希不一致".into());
    }
    // 等回执出现
    let hash_hex = format!("0x{}", hex::encode(local));
    for _ in 0..50 {
        let receipt = client.call("eth_getTransactionReceipt", json!([&hash_hex]))?;
        if !receipt.is_null() {
            return Ok(local);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("等回执超时".into())
}

/// 演示入口：付款 → 扫描 → 挖空块 → 观察确认数。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".into());
    let client = Client::new(&url);
    println!("节点      {url}");
    println!("链 ID     {}", client.chain_id()?);
    println!("收款地址  {}", address_hex(&account_1()));

    let hash = send_one_eth(&client)?;
    let tx = client.get_transaction(&hash)?.ok_or("节点上应有这笔交易")?;
    let block_number = u64::try_from(value_as_quantity(&tx["blockNumber"])?)?;
    println!("交易哈希  0x{}", hex::encode(hash));
    println!("所在区块  {block_number}");

    let payments = scan_native_payments(&client, &account_1(), block_number, block_number)?;
    println!("扫到付款  {} 笔", payments.len());
    if let Some(p) = payments.first() {
        match p.asset {
            Asset::Native { amount } => {
                println!(
                    "  from={}…  amount={} wei",
                    hex::encode(&p.from[..4]),
                    amount
                );
            }
            Asset::Token { .. } => unreachable!("演示只发原生币"),
        }
    }

    let mut latest = client.block_number()?;
    let mut conf = confirmations(latest, block_number);
    println!(
        "确认数    {conf}（最新区块 {latest}）  已确认(需3)? {}",
        is_confirmed(conf, 3)
    );

    while !is_confirmed(conf, 3) {
        let _ = client.call("evm_mine", json!([]))?;
        latest = client.block_number()?;
        conf = confirmations(latest, block_number);
        println!(
            "确认数    {conf}（最新区块 {latest}）  已确认(需3)? {}",
            is_confirmed(conf, 3)
        );
    }
    println!("可以按商城业务放行发货了（本演示阈值=3，主网通常更高）");
    Ok(())
}
