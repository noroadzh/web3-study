//! 练习 7 的集成测试：连接真实的 Anvil 节点，对应 OpenSpec 规格 `eth-rpc` 中需要节点的场景。
//! 每个测试启动一条独立的全新链，测试结束自动关闭。

use ex07_eth_rpc::anvil::TestNode;
use ex07_eth_rpc::{Client, RpcError};

/// Hardhat / Anvil 公开测试账户 #0 的地址。
const ACCOUNT_0: &str = "f39Fd6e51aad88F6F4ce6aB8827279cffFb92266";

/// 测试辅助：账户 #0 的 20 字节地址。
fn account_0() -> [u8; 20] {
    hex::decode(ACCOUNT_0).unwrap().try_into().unwrap()
}

/// 规则：测试节点启动后可以响应请求，释放后进程终止、端口不再响应。
/// 数据：本机 Anvil；释放后对同一地址的请求应返回网络错误。
#[test]
fn test_node_starts_and_stops() {
    let node = TestNode::start();
    let url = node.url().to_string();
    assert_eq!(Client::new(&url).chain_id(), Ok(31337));
    drop(node);
    assert!(matches!(
        Client::new(&url).chain_id(),
        Err(RpcError::Transport(_))
    ));
}

/// 规则：读取链 ID、区块号、余额、nonce、Gas 价格。
/// 数据：全新 Anvil 的默认状态——链 ID 31337、区块 0、账户 #0 有 10000 ETH 且未发过交易。
#[test]
fn reads_fresh_chain_state() {
    let node = TestNode::start();
    let client = Client::new(node.url());
    assert_eq!(client.chain_id(), Ok(31337));
    assert_eq!(client.block_number(), Ok(0));
    assert_eq!(
        client.get_balance(&account_0()),
        Ok(10_000 * 10u128.pow(18))
    );
    assert_eq!(client.get_transaction_count(&account_0(), "latest"), Ok(0));
    assert!(client.gas_price().unwrap() > 0);
}

/// 规则：查询不存在的交易返回 None，而不是错误。
/// 数据：全新链上一个随意构造的哈希（32 个 0x11 字节）。
#[test]
fn missing_transaction_is_none() {
    let node = TestNode::start();
    assert_eq!(
        Client::new(node.url()).get_transaction(&[0x11; 32]),
        Ok(None)
    );
}

/// 规则：节点返回的错误与网络错误都作为错误值返回。
/// 数据：调用不存在的方法 eth_noSuchMethod；向本机 1 号端口（无服务监听）发请求。
#[test]
fn node_and_network_errors() {
    let node = TestNode::start();
    let result = Client::new(node.url()).call("eth_noSuchMethod", serde_json::json!([]));
    assert!(matches!(result, Err(RpcError::Rpc { .. })), "{result:?}");
    let unreachable = Client::new("http://127.0.0.1:1").chain_id();
    assert!(
        matches!(unreachable, Err(RpcError::Transport(_))),
        "{unreachable:?}"
    );
}
