//! # 练习 5：事件日志——确认"用户付款了"的原理
//!
//! 学什么：代币转账成功后，代币合约会发出 `Transfer(from, to, amount)` 事件，节点把它记成一条日志：
//!
//! ```text
//! address  代币合约（例如 USDT 合约）
//! topics   [0] Keccak256("Transfer(address,address,uint256)")  ← 事件主题：这是什么事件
//!          [1] from（左侧补零到 32 字节）                        ← indexed 参数放在 topics，可被过滤
//!          [2] to
//! data     amount（32 字节）                                     ← 非 indexed 参数按 ABI 编码放在 data
//! ```
//!
//! 商城按"代币合约 + Transfer 主题 + to = 自己的收款地址"过滤日志，就能找到所有付给自己的款。
//!
//! 演示：`cargo run -p ex05-eth-event-logs --example demo`
//! 测试：`cargo test -p ex05-eth-event-logs`
//! 笔记：本文件夹的 `README.md`

use sha3::{Digest, Keccak256};

/// 一条事件日志（只保留解码需要的字段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    /// 发出事件的合约地址；对代币转账来说就是代币合约，用来区分 USDT 和其他代币。
    pub address: [u8; 20],
    /// 主题列表：topics[0] 是事件主题，其后是 indexed 参数，最多 4 个。
    pub topics: Vec<[u8; 32]>,
    /// 非 indexed 参数的 ABI 编码。
    pub data: Vec<u8>,
}

/// 解码后的 ERC-20 转账。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// 代币合约地址（哪种代币）。
    pub token: [u8; 20],
    /// 付款方。
    pub from: [u8; 20],
    /// 收款方。
    pub to: [u8; 20],
    /// 金额，最小单位（需结合代币的 decimals 换算）。
    pub amount: u128,
}

/// 日志不是合法 ERC-20 Transfer 时的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    /// topic0 不是 Transfer 事件主题（可能是 Approval 等其他事件）。
    NotTransfer,
    /// 是 Transfer 主题但主题数量不是 3（例如 ERC-721 的 Transfer 有 4 个主题）。
    NotErc20Transfer,
    /// data 不是恰好 32 字节，或金额超过 u128。
    InvalidData,
    /// from/to 主题的高 12 字节不为 0，不是合法地址。
    InvalidAddress,
}

/// ERC-20 Transfer 事件的规范签名。
pub const TRANSFER_SIGNATURE: &str = "Transfer(address,address,uint256)";

/// 计算事件主题：Keccak-256(规范事件签名)，完整 32 字节。
pub fn event_topic(signature: &str) -> [u8; 32] {
    // 与函数选择器同源（都是签名的 Keccak-256），但主题保留完整 32 字节，几乎不可能撞车
    Keccak256::digest(signature.as_bytes()).into()
}

/// 把地址转成 32 字节主题（左侧补 12 个零字节），用于按 from/to 过滤日志。
pub fn address_topic(address: &[u8; 20]) -> [u8; 32] {
    // 每个主题固定 32 字节，indexed 的地址与 ABI 编码一样左侧补零
    ex04_eth_abi::address_word(address)
}

/// 把日志解码为 ERC-20 转账。
///
/// - 输入：一条日志
/// - 输出：代币、from、to、金额
/// - 错误：不是合法的 ERC-20 Transfer 日志时返回 [`LogError`]
pub fn decode_erc20_transfer(log: &Log) -> Result<Transfer, LogError> {
    use ex04_eth_abi::{decode, ParamType, Token};
    // 关卡 1：topic0 决定"这是什么事件"。Approval 与 Transfer 结构完全一样，只能靠它区分
    if log.topics.first() != Some(&event_topic(TRANSFER_SIGNATURE)) {
        return Err(LogError::NotTransfer);
    }
    // 关卡 2：ERC-20 Transfer 恰好 3 个主题。ERC-721 的签名相同，但 tokenId 也是 indexed，共 4 个
    if log.topics.len() != 3 {
        return Err(LogError::NotErc20Transfer);
    }
    // 关卡 3：data 只装金额，必须恰好 32 字节（练习 4 的 decode 不检查末尾多余字节，这里补上）
    if log.data.len() != 32 {
        return Err(LogError::InvalidData);
    }
    // indexed 参数各占一个主题；每个主题恰好是一个 32 字节 ABI 槽，可以直接用练习 4 的解码
    let address_of = |topic: &[u8; 32]| match decode(&[ParamType::Address], topic).ok()?.as_slice()
    {
        [Token::Address(a)] => Some(*a),
        _ => None,
    };
    let amount = match decode(&[ParamType::Uint], &log.data).ok().as_deref() {
        Some([Token::Uint(v)]) => *v,
        _ => return Err(LogError::InvalidData),
    };
    Ok(Transfer {
        token: log.address,
        from: address_of(&log.topics[1]).ok_or(LogError::InvalidAddress)?,
        to: address_of(&log.topics[2]).ok_or(LogError::InvalidAddress)?,
        amount,
    })
}

/// 测试：对应 OpenSpec 规格 `eth-event-log` 的场景。
#[cfg(test)]
mod tests {
    use super::*;
    use ex01_eth_address::to_checksum;

    /// 测试辅助：十六进制 → 定长字节数组。
    fn arr<const N: usize>(s: &str) -> [u8; N] {
        hex::decode(s.trim_start_matches("0x"))
            .unwrap()
            .try_into()
            .unwrap()
    }

    /// 主网真实日志：区块 26565490，交易 0x4b1fab7aee6de25d471eca55b61ffac0dadbc784c9373a58f49646dc4d8ab5cd，
    /// logIndex 0x1d，由公共节点 eth_getLogs 取得，可在区块浏览器核对。
    fn mainnet_usdt_log() -> Log {
        Log {
            address: arr("dac17f958d2ee523a2206206994597c13d831ec7"),
            topics: vec![
                arr("ddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef"),
                arr("000000000000000000000000aef2ad7abb651945e6d24276715f25bded0ad41e"),
                arr("000000000000000000000000b4ef300b1139d1dc313b29d2f19970b10a63bfc8"),
            ],
            data: hex::decode("0000000000000000000000000000000000000000000000000000002ee5fcfb8b")
                .unwrap(),
        }
    }

    /// 规则：事件主题是 Keccak256(规范事件签名) 的完整 32 字节（选择器只取 4 字节，主题不截断）。
    /// 数据：Python eth-utils `keccak(text=签名)` 的结果。
    #[test]
    fn erc20_event_topics() {
        assert_eq!(
            hex::encode(event_topic("Transfer(address,address,uint256)")),
            "ddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef"
        );
        assert_eq!(
            hex::encode(event_topic("Approval(address,address,uint256)")),
            "8c5be1e5ebec7d5bd14f71427d1e84f3dd0314c0f7b2291e5b200ac8c7c3b925"
        );
    }

    /// 规则：地址主题 = 左侧补 12 个零字节；用它过滤日志就能只取"转给某地址"的记录。
    /// 数据：真实日志的收款方，其主题应与 topics[2] 完全相同。
    #[test]
    fn address_topic_matches_log() {
        let to = arr("b4Ef300b1139d1dC313B29D2F19970b10A63BFC8");
        assert_eq!(address_topic(&to), mainnet_usdt_log().topics[2]);
    }

    /// 规则：解码出代币（日志 address）、from（topics[1]）、to（topics[2]）、金额（data）。
    /// 数据：主网真实 USDT 日志；地址校验和与金额由 Python eth-utils 独立算出。
    #[test]
    fn decodes_mainnet_usdt_transfer() {
        let t = decode_erc20_transfer(&mainnet_usdt_log()).unwrap();
        assert_eq!(
            to_checksum(&t.token),
            "0xdAC17F958D2ee523a2206206994597C13D831ec7"
        );
        assert_eq!(
            to_checksum(&t.from),
            "0xaef2ad7aBB651945e6D24276715f25BDED0ad41e"
        );
        assert_eq!(
            to_checksum(&t.to),
            "0xb4Ef300b1139d1dC313B29D2F19970b10A63BFC8"
        );
        assert_eq!(t.amount, 201_427_057_547);
    }

    /// 规则：topic0 不是 Transfer 主题时拒绝——Approval 事件也有 3 个主题和 32 字节 data，
    /// 结构完全相同，不检查 topic0 就会把"授权"误当成"付款"。
    /// 数据：真实日志的 topic0 换成 Approval 主题（eth-utils 算出）。
    #[test]
    fn rejects_other_events() {
        let mut log = mainnet_usdt_log();
        log.topics[0] = arr("8c5be1e5ebec7d5bd14f71427d1e84f3dd0314c0f7b2291e5b200ac8c7c3b925");
        assert_eq!(decode_erc20_transfer(&log), Err(LogError::NotTransfer));
    }

    /// 规则：ERC-721（NFT）的 Transfer 事件签名与 ERC-20 相同、topic0 也相同，
    /// 但 tokenId 也是 indexed 参数，所以有 4 个主题、data 为空，必须拒绝。
    /// 数据：手工构造的 ERC-721 Transfer 日志（tokenId = 1）。
    #[test]
    fn rejects_erc721_transfer() {
        let mut log = mainnet_usdt_log();
        log.topics.push(arr(
            "0000000000000000000000000000000000000000000000000000000000000001",
        ));
        log.data.clear();
        assert_eq!(decode_erc20_transfer(&log), Err(LogError::NotErc20Transfer));
    }

    /// 规则：data 必须恰好 32 字节；地址主题高 12 字节必须为 0。
    /// 数据：真实日志的 data 截成 31 字节；真实日志 topics[1] 的第一个字节改为 0x01。
    #[test]
    fn rejects_bad_data_and_address() {
        let mut short = mainnet_usdt_log();
        short.data.truncate(31);
        assert_eq!(decode_erc20_transfer(&short), Err(LogError::InvalidData));

        let mut long = mainnet_usdt_log();
        long.data.extend([0u8; 32]);
        assert_eq!(decode_erc20_transfer(&long), Err(LogError::InvalidData));

        let mut bad = mainnet_usdt_log();
        bad.topics[1][0] = 0x01;
        assert_eq!(decode_erc20_transfer(&bad), Err(LogError::InvalidAddress));
    }
}
