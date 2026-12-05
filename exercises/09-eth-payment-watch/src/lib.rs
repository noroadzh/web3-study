//! # 练习 9：收款确认
//!
//! 学什么：商城如何发现「谁付了多少、哪种币」，以及为什么要等确认数。
//!
//! ```text
//! 原生币：逐块 eth_getBlockByNumber(..., true)，筛 to = 收款地址、value > 0
//! 代币：  eth_getLogs（代币合约 + Transfer + to = 收款地址）→ 练习 5 解码
//! 确认数：latest - 交易所在区块 + 1；达到阈值才敢放行发货
//! 重组：  日志 removed=true 必须忽略（那笔付款在分叉上已消失）
//! ```
//!
//! 演示：先在另一个终端运行 `anvil`，再运行 `cargo run -p ex09-eth-payment-watch --example demo`
//! 测试：`cargo test -p ex09-eth-payment-watch`（需要已安装 Foundry 的 anvil）
//! 笔记：本文件夹的 `README.md`

use ex05_eth_event_logs::{
    address_topic, decode_erc20_transfer, event_topic, Log, LogError, TRANSFER_SIGNATURE,
};
use ex07_eth_rpc::{address_hex, parse_data, quantity, value_as_quantity, Client, RpcError};
use serde_json::{json, Value};
use std::fmt;
use std::time::Duration;

/// 一笔已观察到的付款。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    /// 交易哈希。
    pub tx_hash: [u8; 32],
    /// 交易所在区块号。
    pub block_number: u64,
    /// 付款方。
    pub from: [u8; 20],
    /// 收款方。
    pub to: [u8; 20],
    /// 资产种类与金额。
    pub asset: Asset,
}

/// 付款资产：原生币或 ERC-20 代币。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asset {
    /// 链的原生币（ETH / OKB 等），金额单位 wei。
    Native {
        /// 金额（wei）。
        amount: u128,
    },
    /// ERC-20 代币，金额为代币最小单位。
    Token {
        /// 代币合约地址。
        token: [u8; 20],
        /// 金额（最小单位）。
        amount: u128,
    },
}

/// 收款扫描与等待确认过程中可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum WatchError {
    /// 节点或网络错误。
    Rpc(RpcError),
    /// 日志不是合法 ERC-20 Transfer。
    Log(LogError),
    /// 等待确认超时。
    Timeout,
    /// 节点返回的数据缺少字段或格式不对。
    InvalidResponse(String),
}

impl fmt::Display for WatchError {
    /// 输出给人看的中文错误信息。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WatchError::Rpc(e) => write!(f, "RPC 错误：{e}"),
            WatchError::Log(e) => write!(f, "日志错误：{e:?}"),
            WatchError::Timeout => write!(f, "等待确认超时"),
            WatchError::InvalidResponse(e) => write!(f, "响应无效：{e}"),
        }
    }
}

impl std::error::Error for WatchError {}

impl From<RpcError> for WatchError {
    /// 让 RPC 错误可以用 `?` 直接转换。
    fn from(e: RpcError) -> Self {
        WatchError::Rpc(e)
    }
}

impl From<LogError> for WatchError {
    /// 让日志解码错误可以用 `?` 直接转换。
    fn from(e: LogError) -> Self {
        WatchError::Log(e)
    }
}

/// 把 `eth_getLogs` 返回的单条日志 JSON 转成练习 5 的 [`Log`]。
///
/// - 错误：缺字段、格式不对，或 `removed` 为 true 时返回 [`WatchError::InvalidResponse`]（调用方应跳过重组日志）
pub fn parse_rpc_log(value: &Value) -> Result<Log, WatchError> {
    // 重组后节点会把该日志标成 removed；继续当付款处理会导致重复或虚记
    if value.get("removed").and_then(|v| v.as_bool()) == Some(true) {
        return Err(WatchError::InvalidResponse("日志已被重组移除".into()));
    }
    let address = parse_address_field(value, "address")?;
    let topics_val = value
        .get("topics")
        .and_then(|t| t.as_array())
        .ok_or_else(|| WatchError::InvalidResponse("日志缺少 topics".into()))?;
    let mut topics = Vec::with_capacity(topics_val.len());
    for (i, t) in topics_val.iter().enumerate() {
        let s = t
            .as_str()
            .ok_or_else(|| WatchError::InvalidResponse(format!("topics[{i}] 不是字符串")))?;
        let bytes = parse_data(s)?;
        let topic: [u8; 32] = bytes
            .try_into()
            .map_err(|_| WatchError::InvalidResponse(format!("topics[{i}] 不是 32 字节")))?;
        topics.push(topic);
    }
    let data_hex = value
        .get("data")
        .and_then(|d| d.as_str())
        .ok_or_else(|| WatchError::InvalidResponse("日志缺少 data".into()))?;
    Ok(Log {
        address,
        topics,
        data: parse_data(data_hex)?,
    })
}

/// 解析 JSON 里的地址字段（data 格式的 20 字节）。
fn parse_address_field(value: &Value, name: &str) -> Result<[u8; 20], WatchError> {
    let s = value
        .get(name)
        .and_then(|v| v.as_str())
        .ok_or_else(|| WatchError::InvalidResponse(format!("缺少字段 {name}")))?;
    let bytes = parse_data(s)?;
    bytes
        .try_into()
        .map_err(|_| WatchError::InvalidResponse(format!("{name} 不是 20 字节地址")))
}

/// 解析 32 字节哈希字段。
fn parse_hash_field(value: &Value, name: &str) -> Result<[u8; 32], WatchError> {
    let s = value
        .get(name)
        .and_then(|v| v.as_str())
        .ok_or_else(|| WatchError::InvalidResponse(format!("缺少字段 {name}")))?;
    let bytes = parse_data(s)?;
    bytes
        .try_into()
        .map_err(|_| WatchError::InvalidResponse(format!("{name} 不是 32 字节哈希")))
}

/// 计算确认数：`最新区块号 - 交易所在区块号 + 1`（与常见钱包一致）。
pub fn confirmations(latest_block: u64, inclusion_block: u64) -> u64 {
    // 交易所在的那个块本身算第 1 个确认
    latest_block
        .saturating_sub(inclusion_block)
        .saturating_add(1)
}

/// 确认数是否已达到（或超过）给定阈值。
pub fn is_confirmed(confirmations: u64, required: u64) -> bool {
    confirmations >= required
}

/// 在区块范围内扫描发往 `payee` 的原生币转账。
pub fn scan_native_payments(
    client: &Client,
    payee: &[u8; 20],
    from_block: u64,
    to_block: u64,
) -> Result<Vec<Payment>, WatchError> {
    let mut payments = Vec::new();
    for block_number in from_block..=to_block {
        // true = 返回完整交易对象，才能读 to / value / from
        let block = client.call(
            "eth_getBlockByNumber",
            json!([quantity(block_number as u128), true]),
        )?;
        if block.is_null() {
            return Err(WatchError::InvalidResponse(format!(
                "区块 {block_number} 不存在"
            )));
        }
        let txs = block
            .get("transactions")
            .and_then(|t| t.as_array())
            .ok_or_else(|| WatchError::InvalidResponse("区块缺少 transactions".into()))?;
        for tx in txs {
            // 合约创建交易的 to 为 null，不是付款
            let Some(to_str) = tx.get("to").and_then(|t| t.as_str()) else {
                continue;
            };
            let to = parse_data(to_str)?;
            let to: [u8; 20] = match to.try_into() {
                Ok(a) => a,
                Err(_) => continue,
            };
            if &to != payee {
                continue;
            }
            let value = value_as_quantity(&tx["value"])?;
            if value == 0 {
                continue;
            }
            payments.push(Payment {
                tx_hash: parse_hash_field(tx, "hash")?,
                block_number,
                from: parse_address_field(tx, "from")?,
                to,
                asset: Asset::Native { amount: value },
            });
        }
    }
    Ok(payments)
}

/// 在区块范围内扫描发往 `payee` 的 ERC-20 Transfer（指定代币合约）。
pub fn scan_token_payments(
    client: &Client,
    token: &[u8; 20],
    payee: &[u8; 20],
    from_block: u64,
    to_block: u64,
) -> Result<Vec<Payment>, WatchError> {
    // topics[0]=Transfer，topics[1]=任意 from（null），topics[2]=收款地址
    let filter = json!({
        "address": address_hex(token),
        "fromBlock": quantity(from_block as u128),
        "toBlock": quantity(to_block as u128),
        "topics": [
            format!("0x{}", hex::encode(event_topic(TRANSFER_SIGNATURE))),
            Value::Null,
            format!("0x{}", hex::encode(address_topic(payee))),
        ]
    });
    let logs = client.call("eth_getLogs", json!([filter]))?;
    let logs = logs
        .as_array()
        .ok_or_else(|| WatchError::InvalidResponse("eth_getLogs 结果不是数组".into()))?;
    let mut payments = Vec::new();
    for entry in logs {
        // 重组日志：不当作付款（parse_rpc_log 会返回 InvalidResponse）
        let log = match parse_rpc_log(entry) {
            Ok(log) => log,
            Err(WatchError::InvalidResponse(msg)) if msg.contains("重组") => continue,
            Err(e) => return Err(e),
        };
        let transfer = decode_erc20_transfer(&log)?;
        payments.push(Payment {
            tx_hash: parse_hash_field(entry, "transactionHash")?,
            block_number: u64::try_from(value_as_quantity(&entry["blockNumber"])?)
                .map_err(|_| WatchError::InvalidResponse("blockNumber 超出 u64".into()))?,
            from: transfer.from,
            to: transfer.to,
            asset: Asset::Token {
                token: transfer.token,
                amount: transfer.amount,
            },
        });
    }
    Ok(payments)
}

/// 轮询直到 `inclusion_block` 的确认数达到 `required`，或超时。
pub fn wait_until_confirmed(
    client: &Client,
    inclusion_block: u64,
    required: u64,
    timeout: Duration,
) -> Result<u64, WatchError> {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        let latest = client.block_number()?;
        let conf = confirmations(latest, inclusion_block);
        if is_confirmed(conf, required) {
            return Ok(conf);
        }
        if std::time::Instant::now() >= deadline {
            return Err(WatchError::Timeout);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// 单元测试：日志解析与确认数（不需要节点）。链上扫描测试在 `tests/watch.rs`。
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 规则：合法日志能转成练习 5 的 Log；address/topics/data 按 data 格式解析。
    /// 数据：按 Anvil eth_getLogs 字段形状构造，金额与地址自拟。
    #[test]
    fn parses_rpc_log() {
        let topic0 = event_topic(TRANSFER_SIGNATURE);
        let from = [0x11; 20];
        let to = [0x22; 20];
        let value = json!({
            "address": "0x3333333333333333333333333333333333333333",
            "topics": [
                format!("0x{}", hex::encode(topic0)),
                format!("0x{}", hex::encode(address_topic(&from))),
                format!("0x{}", hex::encode(address_topic(&to))),
            ],
            // 1000 = 0x3e8，左侧补零到 32 字节（与 ABI uint256 编码一致）
            "data": "0x00000000000000000000000000000000000000000000000000000000000003e8",
            "removed": false
        });
        let log = parse_rpc_log(&value).unwrap();
        assert_eq!(log.address, [0x33; 20]);
        let transfer = decode_erc20_transfer(&log).unwrap();
        assert_eq!(transfer.amount, 1000);
        assert_eq!(transfer.to, to);
    }

    /// 规则：removed=true 的日志必须拒绝，不能当成有效付款。
    /// 数据：同上日志，removed 改为 true。
    #[test]
    fn rejects_removed_log() {
        let value = json!({
            "address": "0x3333333333333333333333333333333333333333",
            "topics": [],
            "data": "0x",
            "removed": true
        });
        assert!(matches!(
            parse_rpc_log(&value),
            Err(WatchError::InvalidResponse(_))
        ));
    }

    /// 规则：确认数 = latest - inclusion + 1；达到阈值才算已确认。
    /// 数据：inclusion=1，latest=1 → 1；latest=3 → 3。
    #[test]
    fn confirmation_math() {
        assert_eq!(confirmations(1, 1), 1);
        assert_eq!(confirmations(3, 1), 3);
        assert!(!is_confirmed(1, 3));
        assert!(is_confirmed(3, 3));
    }
}
