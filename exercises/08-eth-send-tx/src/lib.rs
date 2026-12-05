//! # 练习 8：发送交易
//!
//! 学什么：一笔转账从构造到上链的完整流程，以及每个参数从哪里来。
//!
//! ```text
//! 向节点查询：链 ID、nonce、基础费、建议小费      （练习 7 的 JSON-RPC）
//!   → 构造 EIP-1559 交易并用私钥签名               （练习 3）
//!   → eth_sendRawTransaction 广播，得到交易哈希
//!   → 轮询 eth_getTransactionReceipt，直到交易上链，读取成功与否、gas 消耗
//! ```
//!
//! 演示：先在另一个终端运行 `anvil`，再运行 `cargo run -p ex08-eth-send-tx --example demo`
//! 测试：`cargo test -p ex08-eth-send-tx`（需要已安装 Foundry 的 anvil）
//! 笔记：本文件夹的 `README.md`

use ex03_eth_transaction::{Eip1559Tx, TxError};
use ex07_eth_rpc::{parse_data, value_as_quantity, Client, RpcError};
use serde_json::{json, Value};
use std::fmt;
use std::time::Duration;

/// 交易回执：交易上链后节点给出的执行结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// 是否执行成功（status = 1）。失败的交易同样上链、同样扣手续费，只是状态改动被撤销。
    pub success: bool,
    /// 所在区块号。
    pub block_number: u64,
    /// 实际消耗的 gas 数量（普通转账固定 21000）。
    pub gas_used: u64,
    /// 实际支付的 Gas 价格（wei/gas）= 基础费 + 实际小费。
    pub effective_gas_price: u128,
}

/// 发送交易过程中可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum SendError {
    /// 节点或网络错误（含节点拒绝交易，如余额不足、nonce 太低）。
    Rpc(RpcError),
    /// 交易签名错误（如私钥无效）。
    Tx(TxError),
    /// 节点返回的交易哈希与本地计算的不一致。
    HashMismatch,
    /// 在超时时间内没有等到回执。
    Timeout,
    /// 节点返回的数据缺少字段或格式不对。
    InvalidResponse(String),
}

impl fmt::Display for SendError {
    /// 输出给人看的中文错误信息。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::Rpc(e) => write!(f, "RPC 错误：{e}"),
            SendError::Tx(e) => write!(f, "交易错误：{e}"),
            SendError::HashMismatch => write!(f, "节点返回的交易哈希与本地计算不一致"),
            SendError::Timeout => write!(f, "等待交易回执超时"),
            SendError::InvalidResponse(e) => write!(f, "响应无效：{e}"),
        }
    }
}

// 实现标准错误 trait，便于和 `?`、`Box<dyn Error>` 等错误处理方式配合使用
impl std::error::Error for SendError {}

impl From<RpcError> for SendError {
    /// 让 RPC 错误可以用 `?` 直接转换。
    fn from(e: RpcError) -> Self {
        SendError::Rpc(e)
    }
}

impl From<TxError> for SendError {
    /// 让交易签名错误可以用 `?` 直接转换。
    fn from(e: TxError) -> Self {
        SendError::Tx(e)
    }
}

/// 解析 `eth_getTransactionReceipt` 返回的回执 JSON。
///
/// - 错误：缺少 status、blockNumber、gasUsed、effectiveGasPrice 或格式不对时返回 [`SendError::InvalidResponse`]
pub fn parse_receipt(receipt: &Value) -> Result<Receipt, SendError> {
    // 每个字段都必须存在且是合法 quantity；缺任何一个都说明响应不完整，不能猜默认值
    let field = |name: &str| {
        value_as_quantity(&receipt[name])
            .map_err(|_| SendError::InvalidResponse(format!("回执缺少或无法解析字段 {name}")))
    };
    let to_u64 = |name: &str| {
        field(name).and_then(|v| {
            u64::try_from(v).map_err(|_| SendError::InvalidResponse(format!("{name} 超出 u64")))
        })
    };
    Ok(Receipt {
        // 拜占庭升级（2017）之后回执用 status 表示成功（1）或失败（0）
        success: field("status")? == 1,
        block_number: to_u64("blockNumber")?,
        gas_used: to_u64("gasUsed")?,
        effective_gas_price: field("effectiveGasPrice")?,
    })
}

/// 普通转账（向非合约地址转原生币）固定消耗的 gas。
pub const TRANSFER_GAS: u64 = 21_000;

/// 由私钥推出地址（练习 1）。
pub fn address_of_key(private_key: &[u8; 32]) -> Result<[u8; 20], SendError> {
    let public_key = ex01_eth_address::public_key_from_private(private_key)
        .map_err(|_| SendError::Tx(TxError::InvalidPrivateKey))?;
    Ok(ex01_eth_address::address_from_public(&public_key))
}

/// 根据节点当前状态构造一笔 EIP-1559 原生币转账（尚未签名）。
///
/// - 输入：节点客户端、发送方地址、接收方地址、金额（wei）
/// - 输出：链 ID、nonce、手续费都已按节点状态填好的交易
pub fn build_transfer(
    client: &Client,
    from: &[u8; 20],
    to: &[u8; 20],
    value: u128,
) -> Result<Eip1559Tx, SendError> {
    // 用 pending：把交易池里还没上链的交易也算上，连续发送时不会重复使用同一个 nonce
    let nonce = client.get_transaction_count(from, "pending")?;
    // 最新区块的基础费由协议根据拥堵程度自动调整，这部分会被销毁
    let latest = client.call("eth_getBlockByNumber", json!(["latest", false]))?;
    let base_fee = value_as_quantity(&latest["baseFeePerGas"])?;
    // 小费给出块者，取节点建议值
    let priority_fee = value_as_quantity(&client.call("eth_maxPriorityFeePerGas", json!([]))?)?;
    Ok(Eip1559Tx {
        chain_id: client.chain_id()?,
        nonce,
        max_priority_fee_per_gas: priority_fee,
        // 基础费每个区块最多涨 12.5%，留 2 倍余量；实际只扣"基础费 + 小费"，多余部分不会被扣
        max_fee_per_gas: 2 * base_fee + priority_fee,
        gas_limit: TRANSFER_GAS,
        to: Some(*to),
        value,
        data: vec![],
    })
}

/// 广播已签名的原始交易，返回交易哈希（并核对与本地计算的一致）。
pub fn send_raw(client: &Client, raw: &[u8]) -> Result<[u8; 32], SendError> {
    let result = client.call(
        "eth_sendRawTransaction",
        json!([format!("0x{}", hex::encode(raw))]),
    )?;
    let returned = result
        .as_str()
        .ok_or_else(|| SendError::InvalidResponse("交易哈希不是字符串".into()))?;
    // 交易哈希在本地就能算出来（练习 3）；和节点返回的比对，确认节点收到的正是我们签名的这笔
    let local = ex03_eth_transaction::tx_hash(raw);
    if parse_data(returned)? != local {
        return Err(SendError::HashMismatch);
    }
    Ok(local)
}

/// 一步完成：构造、签名、广播一笔转账，返回交易哈希。
pub fn send_transfer(
    client: &Client,
    private_key: &[u8; 32],
    to: &[u8; 20],
    value: u128,
) -> Result<[u8; 32], SendError> {
    let from = address_of_key(private_key)?;
    let tx = build_transfer(client, &from, to, value)?;
    // 私钥只在本地用于签名，发给节点的只有签名后的交易字节
    send_raw(client, &tx.sign(private_key)?)
}

/// 轮询等待交易回执，超时返回 [`SendError::Timeout`]。
pub fn wait_for_receipt(
    client: &Client,
    tx_hash: &[u8; 32],
    timeout: Duration,
) -> Result<Receipt, SendError> {
    let deadline = std::time::Instant::now() + timeout;
    let hash = format!("0x{}", hex::encode(tx_hash));
    loop {
        // 交易还在交易池里（未打包）时，节点返回 null
        let receipt = client.call("eth_getTransactionReceipt", json!([hash]))?;
        if !receipt.is_null() {
            return parse_receipt(&receipt);
        }
        if std::time::Instant::now() >= deadline {
            return Err(SendError::Timeout);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// 单元测试：回执解析（不需要节点）。在真实节点上发送交易的测试在 `tests/send.rs`。
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 测试辅助：一份成功的转账回执（字段格式取自 Anvil 的实际响应，只保留用到的字段）。
    fn receipt_json(status: &str) -> Value {
        json!({
            "status": status,
            "blockNumber": "0x1",
            "gasUsed": "0x5208",
            "effectiveGasPrice": "0x77359401"
        })
    }

    /// 规则：status 0x1 表示成功；gasUsed 0x5208 = 21000；数值字段按 quantity 解析。
    /// 数据：按 Anvil 回执格式构造的 JSON。
    #[test]
    fn parses_successful_receipt() {
        assert_eq!(
            parse_receipt(&receipt_json("0x1")),
            Ok(Receipt {
                success: true,
                block_number: 1,
                gas_used: 21000,
                effective_gas_price: 2_000_000_001
            })
        );
    }

    /// 规则：status 0x0 表示执行失败（交易仍然上链并扣手续费）。
    /// 数据：同上回执，把 status 改为 0x0。
    #[test]
    fn parses_failed_receipt() {
        assert!(!parse_receipt(&receipt_json("0x0")).unwrap().success);
    }

    /// 规则：缺少必要字段时返回"响应无效"，而不是 panic 或给出默认值。
    /// 数据：同上回执，删除 gasUsed 字段。
    #[test]
    fn rejects_incomplete_receipt() {
        let mut receipt = receipt_json("0x1");
        receipt.as_object_mut().unwrap().remove("gasUsed");
        assert!(matches!(
            parse_receipt(&receipt),
            Err(SendError::InvalidResponse(_))
        ));
    }
}
