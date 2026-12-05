//! # 练习 7：读取链上数据（JSON-RPC）
//!
//! 学什么：钱包、区块浏览器、商城后端都是通过节点的 JSON-RPC 接口和区块链对话的。
//! 一次调用就是一个 HTTP POST：
//!
//! ```text
//! 请求 {"jsonrpc":"2.0","id":1,"method":"eth_getBalance","params":["0xf39F…2266","latest"]}
//! 响应 {"jsonrpc":"2.0","id":1,"result":"0x21e19e0c9bab2400000"}   ← 10000 ETH（单位 wei，十六进制）
//! ```
//!
//! 本练习手写请求/响应处理与十六进制编解码，并提供启动本地 Anvil 测试节点的工具（[`anvil`] 模块）。
//!
//! 演示：先在另一个终端运行 `anvil`，再运行 `cargo run -p ex07-eth-rpc --example demo`
//! （用 `RPC_URL=<节点地址>` 可连接其他节点，如 X Layer 测试网）
//! 测试：`cargo test -p ex07-eth-rpc`（需要已安装 Foundry 的 anvil）
//! 笔记：本文件夹的 `README.md`

use serde_json::{json, Value};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

pub mod anvil;

/// 调用节点时可能出现的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcError {
    /// 网络错误：连不上节点、超时、HTTP 状态码异常等。通常可以稍后重试。
    Transport(String),
    /// 节点收到请求但返回了错误对象（如方法不存在、参数错误、余额不足）。
    Rpc {
        /// JSON-RPC 错误码，如 -32601 表示方法不存在。
        code: i64,
        /// 节点给出的错误信息。
        message: String,
    },
    /// 响应不是合法 JSON，或字段格式不符合约定。
    InvalidResponse(String),
}

impl fmt::Display for RpcError {
    /// 输出给人看的中文错误信息。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RpcError::Transport(e) => write!(f, "网络错误：{e}"),
            RpcError::Rpc { code, message } => write!(f, "节点返回错误 {code}：{message}"),
            RpcError::InvalidResponse(e) => write!(f, "响应无效：{e}"),
        }
    }
}

// 实现标准错误 trait，便于和 `?`、`Box<dyn Error>` 等错误处理方式配合使用
impl std::error::Error for RpcError {}

/// 把整数编码为 JSON-RPC 的 quantity 格式：`0x` + 小写十六进制，无前导零（0 写作 `0x0`）。
pub fn quantity(value: u128) -> String {
    // {:x} 本身就不输出前导零，0 输出为 "0"
    format!("0x{value:x}")
}

/// 解析 quantity 格式的整数。
///
/// - 错误：缺少 `0x`、没有数字、有前导零、含非十六进制字符、超过 u128 时返回 [`RpcError::InvalidResponse`]
pub fn parse_quantity(s: &str) -> Result<u128, RpcError> {
    let invalid = || RpcError::InvalidResponse(format!("不是合法的 quantity：{s}"));
    let digits = s.strip_prefix("0x").ok_or_else(invalid)?;
    // 规范要求最短表示：同一个数只有一种写法，比较和缓存时不会出错
    if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
        return Err(invalid());
    }
    // from_str_radix 会拒绝非十六进制字符，并在超出 u128 时报溢出
    u128::from_str_radix(digits, 16).map_err(|_| invalid())
}

/// 解析 data 格式的字节串：`0x` + 偶数个十六进制数字（`0x` 表示空）。
pub fn parse_data(s: &str) -> Result<Vec<u8>, RpcError> {
    let invalid = || RpcError::InvalidResponse(format!("不是合法的 data：{s}"));
    // data 是字节串，每个字节两个十六进制数字，所以长度必须是偶数（与 quantity 不同，允许前导零）
    let digits = s.strip_prefix("0x").ok_or_else(invalid)?;
    hex::decode(digits).map_err(|_| invalid())
}

/// 把 20 字节地址格式化为 `0x` 开头的小写十六进制，用作请求参数。
pub fn address_hex(address: &[u8; 20]) -> String {
    format!("0x{}", hex::encode(address))
}

/// 处理 JSON-RPC 响应文本：取出 `result`，或把 `error` 对象转成 [`RpcError::Rpc`]。
pub fn parse_response(text: &str) -> Result<Value, RpcError> {
    let mut json: Value =
        serde_json::from_str(text).map_err(|e| RpcError::InvalidResponse(e.to_string()))?;
    // JSON-RPC 2.0：成功时有 result，失败时有 error（二者只会出现一个）
    if let Some(error) = json.get("error") {
        return Err(RpcError::Rpc {
            code: error["code"].as_i64().unwrap_or(0),
            message: error["message"].as_str().unwrap_or("").to_string(),
        });
    }
    match json.get_mut("result") {
        // result 可能是 null（例如查询不存在的交易），这是合法结果，交给调用者判断
        Some(result) => Ok(result.take()),
        None => Err(RpcError::InvalidResponse(
            "既没有 result 也没有 error".into(),
        )),
    }
}

/// 把 JSON 中的 quantity 字符串解析为整数（字段缺失或不是字符串时返回错误）。
pub fn value_as_quantity(value: &Value) -> Result<u128, RpcError> {
    let s = value
        .as_str()
        .ok_or_else(|| RpcError::InvalidResponse(format!("期望 quantity 字符串，得到 {value}")))?;
    parse_quantity(s)
}

/// JSON-RPC 客户端：向一个节点地址发送请求。
pub struct Client {
    /// 节点的 HTTP(S) 地址，如 `http://127.0.0.1:8545`。
    url: String,
    /// HTTP 客户端（复用连接）。
    agent: ureq::Agent,
    /// 请求编号：JSON-RPC 用 id 对应请求与响应，这里每次递增。
    next_id: AtomicU64,
}

impl Client {
    /// 创建连接到指定节点的客户端（此时还不会发起网络请求）。
    pub fn new(url: &str) -> Self {
        let config = ureq::Agent::config_builder()
            // 公共节点偶尔很慢，给每次请求设上限，避免程序无限等待
            .timeout_global(Some(std::time::Duration::from_secs(15)))
            // 有的节点出错时返回非 200 状态码、但响应体仍是 JSON-RPC 错误对象，
            // 所以不让 ureq 把状态码直接当错误，由 call 自己判断
            .http_status_as_error(false)
            .build();
        Client {
            url: url.to_string(),
            agent: ureq::Agent::new_with_config(config),
            next_id: AtomicU64::new(1),
        }
    }

    /// 调用任意 JSON-RPC 方法，返回 `result` 字段。
    ///
    /// - 输入：方法名（如 `"eth_blockNumber"`）、参数数组
    /// - 错误：网络错误、节点错误、响应无效分别对应 [`RpcError`] 的三个变体
    pub fn call(&self, method: &str, params: Value) -> Result<Value, RpcError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let body =
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        let mut response = self
            .agent
            .post(&self.url)
            .header("Content-Type", "application/json")
            .send(body.as_str())
            .map_err(|e| RpcError::Transport(e.to_string()))?;
        let status = response.status();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| RpcError::Transport(e.to_string()))?;
        match parse_response(&text) {
            // 状态码异常且响应体也不是 JSON-RPC（如网关返回的 502 网页），归为网络错误
            Err(RpcError::InvalidResponse(_)) if !status.is_success() => {
                Err(RpcError::Transport(format!("HTTP {status}")))
            }
            other => other,
        }
    }

    /// 调用返回 quantity 的方法，并转换为 u64（链 ID、区块号、nonce 都在 u64 范围内）。
    fn call_u64(&self, method: &str, params: Value) -> Result<u64, RpcError> {
        let value = value_as_quantity(&self.call(method, params)?)?;
        u64::try_from(value)
            .map_err(|_| RpcError::InvalidResponse(format!("{method} 的结果超出 u64")))
    }

    /// 链 ID（`eth_chainId`）：以太坊主网 1，Anvil 31337。
    pub fn chain_id(&self) -> Result<u64, RpcError> {
        self.call_u64("eth_chainId", json!([]))
    }

    /// 最新区块号（`eth_blockNumber`）。
    pub fn block_number(&self) -> Result<u64, RpcError> {
        self.call_u64("eth_blockNumber", json!([]))
    }

    /// 地址在最新区块的原生币余额，单位 wei（`eth_getBalance`）。
    pub fn get_balance(&self, address: &[u8; 20]) -> Result<u128, RpcError> {
        // 第二个参数是区块标签："latest" 表示最新已出块的状态
        value_as_quantity(&self.call("eth_getBalance", json!([address_hex(address), "latest"]))?)
    }

    /// 地址已发出的交易数，即下一笔交易应使用的 nonce（`eth_getTransactionCount`）。
    ///
    /// `block` 为 `"latest"`（已上链的）或 `"pending"`（含交易池中等待的）。
    pub fn get_transaction_count(&self, address: &[u8; 20], block: &str) -> Result<u64, RpcError> {
        self.call_u64(
            "eth_getTransactionCount",
            json!([address_hex(address), block]),
        )
    }

    /// 当前建议的 Gas 价格，单位 wei（`eth_gasPrice`）。
    pub fn gas_price(&self) -> Result<u128, RpcError> {
        value_as_quantity(&self.call("eth_gasPrice", json!([]))?)
    }

    /// 按哈希查询交易（`eth_getTransactionByHash`），不存在时返回 `None`。
    pub fn get_transaction(&self, hash: &[u8; 32]) -> Result<Option<Value>, RpcError> {
        let tx = self.call(
            "eth_getTransactionByHash",
            json!([format!("0x{}", hex::encode(hash))]),
        )?;
        // 节点用 null 表示"没有这笔交易"，这不是错误
        Ok((!tx.is_null()).then_some(tx))
    }
}

/// 单元测试：编解码与响应处理（不需要节点）。连接真实节点的测试在 `tests/node.rs`。
#[cfg(test)]
mod tests {
    use super::*;

    /// 规则：quantity 用最短的十六进制表示，0 写作 0x0。
    /// 数据：以太坊 JSON-RPC 文档中的格式示例；10000 ETH 来自 Anvil 账户初始余额 0x21e19e0c9bab2400000。
    #[test]
    fn quantity_roundtrip() {
        assert_eq!(quantity(0), "0x0");
        assert_eq!(quantity(26), "0x1a");
        assert_eq!(parse_quantity("0x0"), Ok(0));
        assert_eq!(parse_quantity("0x1a"), Ok(26));
        assert_eq!(
            parse_quantity("0x21e19e0c9bab2400000"),
            Ok(10_000 * 10u128.pow(18))
        );
    }

    /// 规则：解析时拒绝缺前缀、空数字、前导零、非十六进制字符、超出 u128。
    /// 数据：以太坊 JSON-RPC 文档列出的非法示例（0x、0x0400 类前导零、ff 缺前缀）及超长数字。
    #[test]
    fn quantity_rejects_invalid() {
        for bad in [
            "1a",
            "0x",
            "0x01",
            "0xzz",
            "0x100000000000000000000000000000000",
        ] {
            assert!(parse_quantity(bad).is_err(), "{bad} 应被拒绝");
        }
    }

    /// 规则：data 是 0x 加偶数个十六进制数字；0x 表示空字节串。
    /// 数据：自行构造的合法与非法示例。
    #[test]
    fn data_parsing() {
        assert_eq!(parse_data("0x"), Ok(vec![]));
        assert_eq!(parse_data("0xabcd"), Ok(vec![0xab, 0xcd]));
        assert!(parse_data("abcd").is_err());
        assert!(parse_data("0xabc").is_err());
    }

    /// 规则：有 result 取 result；有 error 返回 RPC 错误；都没有则响应无效。
    /// 数据：JSON-RPC 2.0 规范格式；-32601 是规范定义的"方法不存在"错误码。
    #[test]
    fn response_handling() {
        assert_eq!(
            parse_response(r#"{"jsonrpc":"2.0","id":1,"result":"0x7a69"}"#),
            Ok(Value::from("0x7a69"))
        );
        assert_eq!(
            parse_response(
                r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}"#
            ),
            Err(RpcError::Rpc {
                code: -32601,
                message: "Method not found".into()
            })
        );
        assert!(matches!(
            parse_response(r#"{"jsonrpc":"2.0","id":1}"#),
            Err(RpcError::InvalidResponse(_))
        ));
        assert!(matches!(
            parse_response("not json"),
            Err(RpcError::InvalidResponse(_))
        ));
    }
}
