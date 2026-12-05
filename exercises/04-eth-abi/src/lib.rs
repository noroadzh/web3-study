//! # 练习 4：ABI 编码——调用合约时 data 里装的是什么
//!
//! 学什么：调用合约函数（如 ERC-20 的 `transfer`）时，交易的 data 字段 =
//! **4 字节函数选择器** ‖ **按 32 字节对齐的参数**。查询余额、读取代币符号的返回值也用同样的规则编码。
//!
//! ```text
//! transfer(0x7099…79C8, 100000000)
//! = a9059cbb                                                          ← Keccak256("transfer(address,uint256)") 前 4 字节
//!   00000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c8  ← 地址，左侧补零到 32 字节
//!   0000000000000000000000000000000000000000000000000000000005f5e100  ← 金额，大端序左侧补零
//! ```
//!
//! 支持：address、uint256（≤ u128）、bool、bytes32（静态类型）与 string（动态类型）。
//!
//! 演示：`cargo run -p ex04-eth-abi --example demo`
//! 测试：`cargo test -p ex04-eth-abi`
//! 笔记：本文件夹的 `README.md`

use sha3::{Digest, Keccak256};

/// 一个 ABI 参数值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// 20 字节地址，编码时左侧补 12 个零字节。
    Address([u8; 20]),
    /// 无符号整数 uint256（本练习只支持到 u128），大端序左侧补零。
    Uint(u128),
    /// 布尔值，编码为 0 或 1。
    Bool(bool),
    /// 定长 32 字节，原样编码。
    FixedBytes32([u8; 32]),
    /// UTF-8 字符串，动态类型：头部放偏移，内容放尾部。
    String(String),
}

/// 解码时期望的参数类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamType {
    /// address
    Address,
    /// uint256（本练习只接受 ≤ u128 的值）
    Uint,
    /// bool
    Bool,
    /// bytes32
    FixedBytes32,
    /// string
    String,
}

/// ABI 解码时可能出现的错误。数据来自链上或他人，必须当作不可信输入逐项校验。
#[derive(Debug, PartialEq, Eq)]
pub enum AbiError {
    /// 数据长度不足，读不出完整的 32 字节槽。
    TooShort,
    /// 地址槽的高 12 字节不为 0。
    InvalidAddress,
    /// bool 槽的值不是 0 或 1。
    InvalidBool,
    /// uint256 的值超过 u128（本练习的上限）。
    Overflow,
    /// 动态类型的偏移或长度超出数据范围。
    InvalidOffset,
    /// string 内容不是合法的 UTF-8。
    InvalidUtf8,
    /// 调用数据的选择器与期望的函数不一致。
    SelectorMismatch,
}

/// 计算函数选择器：Keccak-256(函数签名) 的前 4 字节。
///
/// - 输入：规范函数签名，如 `"transfer(address,uint256)"`（不含空格和参数名）
/// - 输出：4 字节选择器
pub fn selector(signature: &str) -> [u8; 4] {
    // 只取 4 字节是为了省 gas（data 越短越便宜）；代价是不同函数偶尔会撞车，编译器会检查同一合约内不冲突
    let hash = Keccak256::digest(signature.as_bytes());
    [hash[0], hash[1], hash[2], hash[3]]
}

/// 把 u128 编码为 32 字节大端序整数（高 16 字节为 0）。
pub fn uint_word(value: u128) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[16..].copy_from_slice(&value.to_be_bytes());
    word
}

/// 把地址编码为 32 字节：左侧 12 个零字节 + 20 字节地址。
pub fn address_word(address: &[u8; 20]) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[12..].copy_from_slice(address);
    word
}

/// 按 ABI 规则编码一组参数（头部 ‖ 尾部）。
///
/// - 输入：参数值列表
/// - 输出：编码后的字节，长度是 32 的倍数
pub fn encode(tokens: &[Token]) -> Vec<u8> {
    // 每个参数在头部都恰好占一个 32 字节的槽：静态参数放值，动态参数放"内容在哪"的偏移
    let head_len = tokens.len() * 32;
    let mut head = Vec::with_capacity(head_len);
    let mut tail = Vec::new();
    for token in tokens {
        match token {
            Token::Address(a) => head.extend(address_word(a)),
            Token::Uint(v) => head.extend(uint_word(*v)),
            Token::Bool(b) => head.extend(uint_word(*b as u128)),
            Token::FixedBytes32(bytes) => head.extend(bytes),
            Token::String(text) => {
                // 偏移从参数区开头算起（不含选择器）= 头部总长 + 前面动态内容已占的长度
                head.extend(uint_word((head_len + tail.len()) as u128));
                // 尾部：32 字节长度 + 内容，内容右侧补零到 32 字节的倍数，保证后续数据仍然对齐
                let bytes = text.as_bytes();
                tail.extend(uint_word(bytes.len() as u128));
                tail.extend(bytes);
                tail.resize(tail.len().div_ceil(32) * 32, 0);
            }
        }
    }
    [head, tail].concat()
}

/// 生成合约调用数据：选择器 ‖ 参数编码。
///
/// - 输入：函数签名、参数值
/// - 输出：可直接放进交易 data 字段的字节
pub fn encode_call(signature: &str, tokens: &[Token]) -> Vec<u8> {
    [selector(signature).to_vec(), encode(tokens)].concat()
}

/// 按给定的类型列表解码 ABI 数据。
///
/// - 输入：期望的参数类型、ABI 编码数据（不含选择器）
/// - 输出：解码出的参数值
/// - 错误：任一校验失败时返回 [`AbiError`]
pub fn decode(types: &[ParamType], data: &[u8]) -> Result<Vec<Token>, AbiError> {
    // 第 i 个参数的头部固定在第 i 个 32 字节槽
    types
        .iter()
        .enumerate()
        .map(|(i, param)| {
            let w = word(data, i * 32)?;
            match param {
                ParamType::Address => {
                    // 高 12 字节必须为 0：否则说明数据不是一个地址（或被篡改），不能静默丢弃高位
                    if w[..12].iter().any(|&b| b != 0) {
                        return Err(AbiError::InvalidAddress);
                    }
                    Ok(Token::Address(w[12..].try_into().expect("20 字节")))
                }
                ParamType::Uint => Ok(Token::Uint(word_to_u128(&w)?)),
                ParamType::Bool => match word_to_u128(&w) {
                    Ok(0) => Ok(Token::Bool(false)),
                    Ok(1) => Ok(Token::Bool(true)),
                    // 只有 0 和 1 是合法的 bool，Solidity 遇到其他值也会回滚
                    _ => Err(AbiError::InvalidBool),
                },
                ParamType::FixedBytes32 => Ok(Token::FixedBytes32(w)),
                ParamType::String => decode_string(data, &w),
            }
        })
        .collect()
}

/// 解码 string：头部槽里是偏移，偏移处先是 32 字节长度，再是内容。
fn decode_string(data: &[u8], head: &[u8; 32]) -> Result<Token, AbiError> {
    let offset = word_to_offset(head)?;
    let len = word_to_offset(&word(data, offset).map_err(|_| AbiError::InvalidOffset)?)?;
    // 偏移和长度都来自外部数据，相加前用 checked_add 防止溢出绕过边界检查
    let start = offset.checked_add(32).ok_or(AbiError::InvalidOffset)?;
    let end = start.checked_add(len).ok_or(AbiError::InvalidOffset)?;
    let bytes = data.get(start..end).ok_or(AbiError::InvalidOffset)?;
    String::from_utf8(bytes.to_vec())
        .map(Token::String)
        .map_err(|_| AbiError::InvalidUtf8)
}

/// 读取从 `offset` 开始的 32 字节槽，越界返回 [`AbiError::TooShort`]。
fn word(data: &[u8], offset: usize) -> Result<[u8; 32], AbiError> {
    let end = offset.checked_add(32).ok_or(AbiError::TooShort)?;
    let slice = data.get(offset..end).ok_or(AbiError::TooShort)?;
    Ok(slice.try_into().expect("32 字节"))
}

/// 把 32 字节大端序整数转为 u128；高 16 字节非零说明超出 u128，返回 [`AbiError::Overflow`]。
pub fn word_to_u128(w: &[u8; 32]) -> Result<u128, AbiError> {
    if w[..16].iter().any(|&b| b != 0) {
        return Err(AbiError::Overflow);
    }
    Ok(u128::from_be_bytes(w[16..].try_into().expect("16 字节")))
}

/// 把偏移/长度槽转为 usize；过大的值不可能指向数据内部，按越界处理。
fn word_to_offset(w: &[u8; 32]) -> Result<usize, AbiError> {
    let value = word_to_u128(w).map_err(|_| AbiError::InvalidOffset)?;
    usize::try_from(value).map_err(|_| AbiError::InvalidOffset)
}

/// 解析合约调用数据：先核对选择器，再解码参数。
///
/// - 输入：期望的函数签名、参数类型、调用数据（选择器 ‖ 参数）
/// - 输出：解码出的参数
/// - 错误：选择器不一致返回 [`AbiError::SelectorMismatch`]，其余见 [`decode`]
pub fn decode_call(
    signature: &str,
    types: &[ParamType],
    call_data: &[u8],
) -> Result<Vec<Token>, AbiError> {
    let (sel, args) = call_data.split_at_checked(4).ok_or(AbiError::TooShort)?;
    // 先认函数再读参数：transfer 与 approve 的参数类型完全相同，只能靠选择器区分
    if sel != selector(signature) {
        return Err(AbiError::SelectorMismatch);
    }
    decode(types, args)
}

/// 测试：对应 OpenSpec 规格 `eth-abi` 的场景，数据由 Python eth-abi 6.0.0 生成。
#[cfg(test)]
mod tests {
    use super::*;

    /// Hardhat 公开测试账户 #1 的地址，作为转账接收方。
    const HARDHAT_1: &str = "70997970C51812dc3A010C7d01b50e0d17dc79C8";

    /// transfer(账户 #1, 100000000) 的调用数据（eth-abi 6.0.0 生成；练习 3 的交易里用过它）。
    const TRANSFER_CALL: &str = "a9059cbb00000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c80000000000000000000000000000000000000000000000000000000005f5e100";

    /// 测试辅助：账户 #1 的 20 字节地址。
    fn hardhat_1() -> [u8; 20] {
        hex::decode(HARDHAT_1).unwrap().try_into().unwrap()
    }

    /// 测试辅助：string 参数。
    fn s(text: &str) -> Token {
        Token::String(text.to_string())
    }

    /// 对照数据：(参数, eth-abi 6.0.0 的编码结果)，覆盖单 string、空串、中文、混合类型、两个 string。
    fn vectors() -> Vec<(Vec<Token>, &'static str)> {
        vec![
            (vec![s("USDT")], "000000000000000000000000000000000000000000000000000000000000002000000000000000000000000000000000000000000000000000000000000000045553445400000000000000000000000000000000000000000000000000000000"),
            (vec![s("")], "00000000000000000000000000000000000000000000000000000000000000200000000000000000000000000000000000000000000000000000000000000000"),
            (vec![s("你好")], "00000000000000000000000000000000000000000000000000000000000000200000000000000000000000000000000000000000000000000000000000000006e4bda0e5a5bd0000000000000000000000000000000000000000000000000000"),
            (vec![Token::Bool(true), Token::FixedBytes32([0x11; 32]), s("Hello, ABI!"), Token::Uint(1 << 100)], "0000000000000000000000000000000000000000000000000000000000000001111111111111111111111111111111111111111111111111111111111111111100000000000000000000000000000000000000000000000000000000000000800000000000000000000000000000000000000010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000b48656c6c6f2c2041424921000000000000000000000000000000000000000000"),
            (vec![s("Tether USD"), s("USDT")], "00000000000000000000000000000000000000000000000000000000000000400000000000000000000000000000000000000000000000000000000000000080000000000000000000000000000000000000000000000000000000000000000a546574686572205553440000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000045553445400000000000000000000000000000000000000000000000000000000"),
            (vec![Token::Uint(u128::MAX)], "00000000000000000000000000000000ffffffffffffffffffffffffffffffff"),
        ]
    }

    /// 规则：选择器 = Keccak256(规范签名) 前 4 字节。
    /// 数据：ERC-20 常用函数，eth-utils `function_signature_to_4byte_selector` 的结果。
    #[test]
    fn erc20_selectors() {
        let cases = [
            ("transfer(address,uint256)", "a9059cbb"),
            ("balanceOf(address)", "70a08231"),
            ("approve(address,uint256)", "095ea7b3"),
            ("transferFrom(address,address,uint256)", "23b872dd"),
            ("decimals()", "313ce567"),
            ("symbol()", "95d89b41"),
            ("totalSupply()", "18160ddd"),
        ];
        for (signature, expected) in cases {
            assert_eq!(hex::encode(selector(signature)), expected, "{signature}");
        }
    }

    /// 规则：静态参数各占 32 字节，地址与整数左侧补零，前面加 4 字节选择器。
    /// 数据：eth-abi 6.0.0 生成的 transfer 与 balanceOf 调用数据。
    #[test]
    fn static_call_data() {
        let transfer = encode_call(
            "transfer(address,uint256)",
            &[Token::Address(hardhat_1()), Token::Uint(100_000_000)],
        );
        assert_eq!(hex::encode(transfer), TRANSFER_CALL);
        let balance_of = encode_call("balanceOf(address)", &[Token::Address(hardhat_1())]);
        assert_eq!(
            hex::encode(balance_of),
            "70a0823100000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c8"
        );
    }

    /// 规则：string 采用头尾结构（头部偏移 + 尾部长度与补零内容）；多个参数时头部在前、尾部依序排列。
    /// 数据：vectors()，与 eth-abi 6.0.0 逐字节比较。
    #[test]
    fn encodes_like_eth_abi() {
        for (tokens, expected) in vectors() {
            assert_eq!(hex::encode(encode(&tokens)), expected, "{tokens:?}");
        }
    }

    /// 测试辅助：由值推出它的类型，用于往返测试。
    fn type_of(token: &Token) -> ParamType {
        match token {
            Token::Address(_) => ParamType::Address,
            Token::Uint(_) => ParamType::Uint,
            Token::Bool(_) => ParamType::Bool,
            Token::FixedBytes32(_) => ParamType::FixedBytes32,
            Token::String(_) => ParamType::String,
        }
    }

    /// 测试辅助：拼接若干个 32 字节槽（每个槽由"第 i 个字节设为某值"描述），便于构造非法数据。
    fn words(slots: &[[u8; 32]]) -> Vec<u8> {
        slots.concat()
    }

    /// 测试辅助：只有第 `index` 个字节为 `value`、其余为 0 的 32 字节槽。
    fn slot(index: usize, value: u8) -> [u8; 32] {
        let mut w = [0u8; 32];
        w[index] = value;
        w
    }

    /// 规则：解码后再编码得到原数据（解码是编码的逆运算）。
    /// 数据：vectors() 中全部 eth-abi 6.0.0 编码结果，以及 transfer 的参数部分。
    #[test]
    fn decode_roundtrip() {
        for (tokens, encoded) in vectors() {
            let types: Vec<ParamType> = tokens.iter().map(type_of).collect();
            let decoded = decode(&types, &hex::decode(encoded).unwrap()).unwrap();
            assert_eq!(decoded, tokens);
        }
        let args = &hex::decode(TRANSFER_CALL).unwrap()[4..];
        let decoded = decode(&[ParamType::Address, ParamType::Uint], args).unwrap();
        assert_eq!(
            decoded,
            vec![Token::Address(hardhat_1()), Token::Uint(100_000_000)]
        );
    }

    /// 规则：解码时对不可信数据逐项校验，非法输入返回错误而不是 panic 或静默截断。
    /// 数据：手工构造的 6 类非法数据——31 字节、地址高位非零、bool=2、uint=2¹²⁸、
    /// string 偏移 0x40 却只有 32 字节数据、string 内容为 0xff（非法 UTF-8）。
    #[test]
    fn decode_rejects_invalid_data() {
        assert_eq!(
            decode(&[ParamType::Uint], &[0u8; 31]),
            Err(AbiError::TooShort)
        );
        assert_eq!(
            decode(&[ParamType::Address], &slot(0, 1)),
            Err(AbiError::InvalidAddress)
        );
        assert_eq!(
            decode(&[ParamType::Bool], &slot(31, 2)),
            Err(AbiError::InvalidBool)
        );
        assert_eq!(
            decode(&[ParamType::Uint], &slot(15, 1)),
            Err(AbiError::Overflow)
        );
        assert_eq!(
            decode(&[ParamType::String], &slot(31, 0x40)),
            Err(AbiError::InvalidOffset)
        );
        let bad_utf8 = words(&[slot(31, 0x20), slot(31, 1), slot(0, 0xff)]);
        assert_eq!(
            decode(&[ParamType::String], &bad_utf8),
            Err(AbiError::InvalidUtf8)
        );
    }

    /// 规则：解析调用数据——选择器一致时返回参数（看懂一笔代币转账"转给谁、转多少"）。
    /// 数据：TRANSFER_CALL（eth-abi 6.0.0 生成）。
    #[test]
    fn decode_transfer_call() {
        let data = hex::decode(TRANSFER_CALL).unwrap();
        let args = decode_call(
            "transfer(address,uint256)",
            &[ParamType::Address, ParamType::Uint],
            &data,
        )
        .unwrap();
        assert_eq!(
            args,
            vec![Token::Address(hardhat_1()), Token::Uint(100_000_000)]
        );
    }

    /// 规则：选择器与期望函数不一致时报错，防止把 approve 误当成 transfer 处理。
    /// 数据：用 approve(address,uint256) 去解析 transfer 的调用数据（参数类型相同，只有选择器不同）。
    #[test]
    fn decode_call_rejects_wrong_selector() {
        let data = hex::decode(TRANSFER_CALL).unwrap();
        let result = decode_call(
            "approve(address,uint256)",
            &[ParamType::Address, ParamType::Uint],
            &data,
        );
        assert_eq!(result, Err(AbiError::SelectorMismatch));
    }
}
