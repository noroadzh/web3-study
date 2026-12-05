//! 练习 9 的集成测试：在 Anvil 上扫描原生币与代币付款，并验证确认数。
//! 对应 OpenSpec 规格 `eth-payment-watch` 的场景。

use ex03_eth_transaction::Eip1559Tx;
use ex04_eth_abi::{encode_call, Token};
use ex07_eth_rpc::anvil::TestNode;
use ex07_eth_rpc::{parse_data, value_as_quantity, Client};
use ex08_eth_send_tx::{send_raw, send_transfer, wait_for_receipt};
use ex09_eth_payment_watch::*;
use serde_json::json;
use std::time::Duration;

/// 1 ETH = 10¹⁸ wei。
const ONE_ETH: u128 = 1_000_000_000_000_000_000;

/// Hardhat 账户 #0 私钥。
fn key_0() -> [u8; 32] {
    hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
        .unwrap()
        .try_into()
        .unwrap()
}

/// 账户 #0 地址。
fn account_0() -> [u8; 20] {
    hex::decode("f39Fd6e51aad88F6F4ce6aB8827279cffFb92266")
        .unwrap()
        .try_into()
        .unwrap()
}

/// 账户 #1 地址（收款方）。
fn account_1() -> [u8; 20] {
    hex::decode("70997970C51812dc3A010C7d01b50e0d17dc79C8")
        .unwrap()
        .try_into()
        .unwrap()
}

/// forge 编译的最小 ERC-20 创建字节码（见设计 D5；`Token.sol` 在本地用 forge 编出）。
fn token_creation_bytecode() -> Vec<u8> {
    let hex = include_str!("token_bytecode.hex").trim();
    let hex = hex.strip_prefix("0x").unwrap_or(hex);
    hex::decode(hex).expect("token bytecode")
}

/// 让 Anvil 挖出一个空块（推进确认数，不依赖真实等待）。
fn mine(client: &Client) {
    client.call("evm_mine", json!([])).unwrap();
}

/// 按节点状态构造并发送一笔合约调用 / 创建（EIP-1559）。
fn send_contract_tx(
    client: &Client,
    key: &[u8; 32],
    to: Option<[u8; 20]>,
    data: Vec<u8>,
    gas_limit: u64,
) -> [u8; 32] {
    let from = ex08_eth_send_tx::address_of_key(key).unwrap();
    let nonce = client.get_transaction_count(&from, "pending").unwrap();
    let latest = client
        .call("eth_getBlockByNumber", json!(["latest", false]))
        .unwrap();
    let base_fee = value_as_quantity(&latest["baseFeePerGas"]).unwrap();
    let priority =
        value_as_quantity(&client.call("eth_maxPriorityFeePerGas", json!([])).unwrap()).unwrap();
    let tx = Eip1559Tx {
        chain_id: client.chain_id().unwrap(),
        nonce,
        max_priority_fee_per_gas: priority,
        max_fee_per_gas: 2 * base_fee + priority,
        gas_limit,
        to,
        value: 0,
        data,
    };
    let hash = send_raw(client, &tx.sign(key).unwrap()).unwrap();
    wait_for_receipt(client, &hash, Duration::from_secs(10)).unwrap();
    hash
}

/// 规则：原生币转入可按收款地址扫到，金额与发送方正确。
/// 数据：账户 #0 → #1 转 1 ETH（练习 8）。
#[test]
fn scans_native_payment() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let hash = send_transfer(&client, &key_0(), &account_1(), ONE_ETH).unwrap();
    let receipt = wait_for_receipt(&client, &hash, Duration::from_secs(10)).unwrap();
    let payments = scan_native_payments(
        &client,
        &account_1(),
        receipt.block_number,
        receipt.block_number,
    )
    .unwrap();
    assert_eq!(payments.len(), 1);
    assert_eq!(payments[0].tx_hash, hash);
    assert_eq!(payments[0].from, account_0());
    assert_eq!(payments[0].asset, Asset::Native { amount: ONE_ETH });
}

/// 规则：ERC-20 Transfer 日志可按代币合约 + 收款地址过滤并解码金额。
/// 数据：部署最小 Token，向账户 #1 转 1000 最小单位。
#[test]
fn scans_token_payment() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let deploy_hash = send_contract_tx(
        &client,
        &key_0(),
        None,
        token_creation_bytecode(),
        1_000_000,
    );
    // send_contract_tx 内部已等待回执；合约地址在回执的 contractAddress 字段
    let receipt_json = client
        .call(
            "eth_getTransactionReceipt",
            json!([format!("0x{}", hex::encode(deploy_hash))]),
        )
        .unwrap();
    let token: [u8; 20] = parse_data(receipt_json["contractAddress"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let transfer_data = encode_call(
        "transfer(address,uint256)",
        &[Token::Address(account_1()), Token::Uint(1000)],
    );
    let tx_hash = send_contract_tx(&client, &key_0(), Some(token), transfer_data, 100_000);
    let transfer_receipt = wait_for_receipt(&client, &tx_hash, Duration::from_secs(10)).unwrap();
    let payments = scan_token_payments(
        &client,
        &token,
        &account_1(),
        transfer_receipt.block_number,
        transfer_receipt.block_number,
    )
    .unwrap();
    assert_eq!(payments.len(), 1);
    assert_eq!(
        payments[0].asset,
        Asset::Token {
            token,
            amount: 1000
        }
    );
    assert_eq!(payments[0].from, account_0());
    assert_eq!(payments[0].tx_hash, tx_hash);
}

/// 规则：确认数随出块增加；未达标时 is_confirmed 为 false。
/// 数据：一笔原生币转账在区块 1，再 evm_mine 两次。
#[test]
fn confirmations_increase_with_mining() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let hash = send_transfer(&client, &key_0(), &account_1(), ONE_ETH).unwrap();
    let receipt = wait_for_receipt(&client, &hash, Duration::from_secs(10)).unwrap();
    assert_eq!(receipt.block_number, 1);
    assert_eq!(confirmations(client.block_number().unwrap(), 1), 1);
    assert!(!is_confirmed(1, 3));
    mine(&client);
    mine(&client);
    assert_eq!(confirmations(client.block_number().unwrap(), 1), 3);
    assert!(is_confirmed(3, 3));
}

/// 规则：wait_until_confirmed 在挖块后于超时前返回。
/// 数据：阈值 2，后台线程挖块。
#[test]
fn waits_until_confirmed() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let hash = send_transfer(&client, &key_0(), &account_1(), ONE_ETH).unwrap();
    let receipt = wait_for_receipt(&client, &hash, Duration::from_secs(10)).unwrap();
    let url = node.url().to_string();
    std::thread::spawn(move || {
        let c = Client::new(&url);
        std::thread::sleep(Duration::from_millis(50));
        let _ = c.call("evm_mine", json!([]));
    });
    let conf =
        wait_until_confirmed(&client, receipt.block_number, 2, Duration::from_secs(5)).unwrap();
    assert!(conf >= 2);
}

/// 规则：达不到确认数时超时返回 Timeout。
/// 数据：要求 1000 个确认，超时 300 ms。
#[test]
fn wait_times_out() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    let result = wait_until_confirmed(&client, 0, 1000, Duration::from_millis(300));
    assert_eq!(result, Err(WatchError::Timeout));
}
