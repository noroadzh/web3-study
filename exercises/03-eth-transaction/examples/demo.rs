//! # 练习 3 演示：一笔 EIP-1559 转账从字段到交易哈希的全过程
//!
//! 学什么：亲眼看到交易字段 → 签名哈希 → 签名 → 原始交易字节 → 交易哈希，
//! 以及节点如何仅凭原始字节就恢复出发送者（交易里并没有 from 字段）。
//!
//! 运行：`cargo run -p ex03-eth-transaction --example demo`
//!
//! 使用 Hardhat 公开测试账户 #0 签名；本演示不打印私钥。

use ex01_eth_address::to_checksum;
use ex03_eth_transaction::{recover_sender, tx_hash, Eip1559Tx};

/// 演示入口：构造、签名并拆解一笔本地链上的 1 ETH 转账。
fn main() {
    // 公开测试私钥（Hardhat 账户 #0），只能用于学习与本地链，不打印
    let private_key: [u8; 32] =
        hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
            .unwrap()
            .try_into()
            .unwrap();
    let to: [u8; 20] = hex::decode("70997970C51812dc3A010C7d01b50e0d17dc79C8")
        .unwrap()
        .try_into()
        .unwrap();

    let tx = Eip1559Tx {
        chain_id: 31337,
        nonce: 0,
        max_priority_fee_per_gas: 1_000_000_000,
        max_fee_per_gas: 2_000_000_000,
        gas_limit: 21000,
        to: Some(to),
        value: 1_000_000_000_000_000_000,
        data: vec![],
    };

    println!("== 1. 交易字段 ==");
    println!("chainId   {}（Anvil/Hardhat 本地链）", tx.chain_id);
    println!("nonce     {}（账户 #0 的第一笔交易）", tx.nonce);
    println!("小费上限  {} wei/gas = 1 Gwei", tx.max_priority_fee_per_gas);
    println!("费用上限  {} wei/gas = 2 Gwei", tx.max_fee_per_gas);
    println!("gas 上限  {}（普通转账固定消耗 21000）", tx.gas_limit);
    println!("to        {}", to_checksum(&to));
    println!("value     {} wei = 1 ETH", tx.value);
    // 最多付出的手续费 = gas 上限 × 费用上限，钱包会预先检查余额是否足够
    println!(
        "最多手续费 {} wei\n",
        tx.gas_limit as u128 * tx.max_fee_per_gas
    );

    println!("== 2. 签名哈希（钱包真正签名的 32 字节）==");
    println!("0x{}\n", hex::encode(tx.signing_hash()));

    println!("== 3. 原始交易（发给节点的字节，0x02 开头表示 EIP-1559）==");
    let raw = tx.sign(&private_key).expect("公开测试私钥有效");
    println!("0x{}（{} 字节）\n", hex::encode(&raw), raw.len());

    println!("== 4. 交易哈希 = Keccak-256(原始交易) ==");
    println!("0x{}\n", hex::encode(tx_hash(&raw)));

    println!("== 5. 节点从原始字节恢复发送者 ==");
    let sender = recover_sender(&raw).expect("交易格式正确");
    println!("{}（Hardhat 账户 #0）", to_checksum(&sender));
}
