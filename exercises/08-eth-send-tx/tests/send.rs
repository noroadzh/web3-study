//! 练习 8 的集成测试：在全新的 Anvil 节点上发送真实交易，对应 OpenSpec 规格 `eth-send-tx` 的场景。
//! 节点接受我们手写编码（练习 3）的交易并认出正确的发送者，也从外部验证了练习 3 的实现。

use ex03_eth_transaction::LegacyTx;
use ex07_eth_rpc::anvil::TestNode;
use ex07_eth_rpc::{Client, RpcError};
use ex08_eth_send_tx::*;
use std::time::Duration;

/// 1 ETH = 10¹⁸ wei。
const ONE_ETH: u128 = 1_000_000_000_000_000_000;
/// 等待回执的超时时间（Anvil 立即出块，留足余量）。
const TIMEOUT: Duration = Duration::from_secs(10);

/// Hardhat / Anvil 公开测试账户 #0 的私钥（全世界公开，切勿存入真实资产）。
fn key_0() -> [u8; 32] {
    hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
        .unwrap()
        .try_into()
        .unwrap()
}

/// 公开测试账户 #0 的地址。
fn account_0() -> [u8; 20] {
    hex::decode("f39Fd6e51aad88F6F4ce6aB8827279cffFb92266")
        .unwrap()
        .try_into()
        .unwrap()
}

/// 公开测试账户 #1 的地址（接收方）。
fn account_1() -> [u8; 20] {
    hex::decode("70997970C51812dc3A010C7d01b50e0d17dc79C8")
        .unwrap()
        .try_into()
        .unwrap()
}

/// 规则：交易参数取自节点——链 ID、pending nonce、基础费 + 小费；普通转账 gas 上限 21000。
/// 数据：全新 Anvil 上账户 #0 的第一笔转账。
#[test]
fn builds_transfer_from_node_state() {
    let node = TestNode::start();
    let tx = build_transfer(
        &Client::new(node.url()),
        &account_0(),
        &account_1(),
        ONE_ETH,
    )
    .unwrap();
    assert_eq!((tx.chain_id, tx.nonce, tx.gas_limit), (31337, 0, 21000));
    assert!(tx.max_fee_per_gas >= tx.max_priority_fee_per_gas);
}

/// 规则：广播后节点返回的哈希与本地 Keccak256(原始交易) 一致，节点认出的发送者是账户 #0；
/// 回执显示成功、gas 消耗 21000、位于区块 1（Anvil 每笔交易立即出一个块）。
/// 数据：账户 #0 → 账户 #1 转 1 ETH。
#[test]
fn sends_transfer_and_waits_for_receipt() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let hash = send_transfer(&client, &key_0(), &account_1(), ONE_ETH).unwrap();
    let tx = client
        .get_transaction(&hash)
        .unwrap()
        .expect("节点上应有这笔交易");
    assert_eq!(
        tx["from"].as_str().unwrap().to_lowercase(),
        "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266"
    );
    let receipt = wait_for_receipt(&client, &hash, TIMEOUT).unwrap();
    assert!(receipt.success);
    assert_eq!((receipt.gas_used, receipt.block_number), (21000, 1));
}

/// 规则：等不到回执时在超时后返回 Timeout，而不是无限等待。
/// 数据：一个从未发送过的交易哈希（32 个 0x22 字节），超时 300 毫秒。
#[test]
fn missing_receipt_times_out() {
    let node = TestNode::start();
    let result = wait_for_receipt(
        &Client::new(node.url()),
        &[0x22; 32],
        Duration::from_millis(300),
    );
    assert_eq!(result, Err(SendError::Timeout));
}

/// 规则：接收方恰好增加转账金额；发送方减少金额 + gas 消耗 × 实际 Gas 价格；nonce 逐笔加 1。
/// 数据：账户 #0 连续两次向账户 #1 各转 1 ETH，用回执里的 gasUsed 与 effectiveGasPrice 计算手续费。
#[test]
fn balances_and_nonce_change_exactly() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let (sender_before, receiver_before) = (
        client.get_balance(&account_0()).unwrap(),
        client.get_balance(&account_1()).unwrap(),
    );
    let mut fees = 0u128;
    for _ in 0..2 {
        let hash = send_transfer(&client, &key_0(), &account_1(), ONE_ETH).unwrap();
        let receipt = wait_for_receipt(&client, &hash, TIMEOUT).unwrap();
        assert!(receipt.success);
        fees += receipt.gas_used as u128 * receipt.effective_gas_price;
    }
    assert_eq!(
        client.get_balance(&account_1()).unwrap(),
        receiver_before + 2 * ONE_ETH
    );
    assert_eq!(
        client.get_balance(&account_0()).unwrap(),
        sender_before - 2 * ONE_ETH - fees
    );
    assert_eq!(client.get_transaction_count(&account_0(), "latest"), Ok(2));
}

/// 规则：节点同样接受练习 3 构造的 EIP-155 传统交易。
/// 数据：账户 #0 向账户 #1 转 12345 wei，gasPrice 取节点的 eth_gasPrice。
#[test]
fn legacy_transaction_is_accepted() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let tx = LegacyTx {
        nonce: client
            .get_transaction_count(&account_0(), "pending")
            .unwrap(),
        gas_price: client.gas_price().unwrap(),
        gas_limit: TRANSFER_GAS,
        to: Some(account_1()),
        value: 12345,
        data: vec![],
        chain_id: 31337,
    };
    let hash = send_raw(&client, &tx.sign(&key_0()).unwrap()).unwrap();
    assert!(wait_for_receipt(&client, &hash, TIMEOUT).unwrap().success);
}

/// 规则：节点拒绝交易（余额不足）时返回节点错误，而不是 panic。
/// 数据：私钥为 32 个 0x01 字节的账户，在全新 Anvil 上余额为 0。
#[test]
fn zero_balance_is_rejected() {
    let node = TestNode::start();
    let result = send_transfer(&Client::new(node.url()), &[0x01; 32], &account_1(), ONE_ETH);
    assert!(
        matches!(result, Err(SendError::Rpc(RpcError::Rpc { .. }))),
        "{result:?}"
    );
}
