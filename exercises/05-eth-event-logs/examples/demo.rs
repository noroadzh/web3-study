//! # 练习 5 演示：拆解一条以太坊主网上真实的 USDT 转账日志
//!
//! 学什么：日志的 address / topics / data 各装什么，以及如何换算成"多少 USDT"。
//!
//! 运行：`cargo run -p ex05-eth-event-logs --example demo`
//!
//! 数据来源：主网区块 26565490，交易 0x4b1fab7aee6de25d471eca55b61ffac0dadbc784c9373a58f49646dc4d8ab5cd，
//! logIndex 0x1d（可在区块浏览器核对）。

use ex01_eth_address::to_checksum;
use ex05_eth_event_logs::{decode_erc20_transfer, event_topic, Log, TRANSFER_SIGNATURE};

/// 测试辅助同款：十六进制 → 定长字节数组。
fn arr<const N: usize>(s: &str) -> [u8; N] {
    hex::decode(s).unwrap().try_into().unwrap()
}

/// 演示入口：逐字段打印日志，再解码并换算金额。
fn main() {
    let log = Log {
        address: arr("dac17f958d2ee523a2206206994597c13d831ec7"),
        topics: vec![
            arr("ddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef"),
            arr("000000000000000000000000aef2ad7abb651945e6d24276715f25bded0ad41e"),
            arr("000000000000000000000000b4ef300b1139d1dc313b29d2f19970b10a63bfc8"),
        ],
        data: hex::decode("0000000000000000000000000000000000000000000000000000002ee5fcfb8b")
            .unwrap(),
    };

    println!("== 1. 原始日志 ==");
    println!(
        "address    0x{}  ← 发出事件的合约（USDT）",
        hex::encode(log.address)
    );
    let notes = ["← 事件主题", "← from（indexed）", "← to（indexed）"];
    for (i, topic) in log.topics.iter().enumerate() {
        println!("topics[{i}]  0x{}  {}", hex::encode(topic), notes[i]);
    }
    println!(
        "data       0x{}  ← amount（非 indexed）",
        hex::encode(&log.data)
    );
    println!(
        "\nKeccak256(\"{TRANSFER_SIGNATURE}\") = 0x{}，与 topics[0] 相同 → 这是 Transfer 事件",
        hex::encode(event_topic(TRANSFER_SIGNATURE))
    );

    println!("\n== 2. 解码 ==");
    let t = decode_erc20_transfer(&log).expect("真实的 ERC-20 Transfer 日志");
    println!("代币  {}", to_checksum(&t.token));
    println!("from  {}", to_checksum(&t.from));
    println!("to    {}", to_checksum(&t.to));
    // USDT 的 decimals() 为 6：链上整数除以 10⁶ 才是 USDT 数量；整数运算避免浮点误差
    println!(
        "金额  {}（最小单位）= {}.{:06} USDT",
        t.amount,
        t.amount / 1_000_000,
        t.amount % 1_000_000
    );
}
