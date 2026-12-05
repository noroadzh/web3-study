//! # RLP 编码（Recursive Length Prefix）
//!
//! 以太坊用 RLP 把交易、区块等结构序列化成字节。它只认两种东西：**字节串**和**列表**
//! （列表里可以再放字节串或列表），不认识整数、字符串、布尔值——这些都要先转成字节串。
//!
//! 编码规则（黄皮书附录 B）：
//!
//! | 内容 | 编码 |
//! |------|------|
//! | 单个字节，值 < 0x80 | 原样输出 |
//! | 0–55 字节的串 | `0x80 + 长度` ‖ 串 |
//! | 更长的串 | `0xb7 + 长度的字节数` ‖ 长度 ‖ 串 |
//! | 总长 0–55 字节的列表 | `0xc0 + 长度` ‖ 各元素编码 |
//! | 更长的列表 | `0xf7 + 长度的字节数` ‖ 长度 ‖ 各元素编码 |

/// RLP 能表示的数据：字节串或列表。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// 字节串（字符串、整数、地址等都要先转成字节串）。
    Bytes(Vec<u8>),
    /// 列表，元素可以是字节串或嵌套列表。
    List(Vec<Item>),
}

/// RLP 解码时可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum RlpError {
    /// 输入被截断：前缀声明的长度超过了剩余字节。
    Truncated,
    /// 一个完整的条目之后还有多余字节。
    TrailingBytes,
    /// 使用了非规范编码（同一个值存在更短的合法编码）。
    NonCanonical,
    /// 期望字节串却遇到列表（或反之）。
    UnexpectedType,
    /// 整数超出 u128 能表示的范围。
    IntegerOverflow,
}

/// 把一个条目编码为 RLP 字节。
///
/// - 输入：字节串或列表
/// - 输出：RLP 编码后的字节
pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        // 单个 < 0x80 的字节直接输出：这类字节自己就能和前缀区分开，省掉 1 字节
        Item::Bytes(bytes) if bytes.len() == 1 && bytes[0] < 0x80 => bytes.clone(),
        Item::Bytes(bytes) => [length_prefix(bytes.len(), 0x80), bytes.clone()].concat(),
        Item::List(items) => {
            // 列表的内容 = 各元素编码直接拼接，前缀里的长度是拼接后的总字节数
            let payload: Vec<u8> = items.iter().flat_map(encode).collect();
            [length_prefix(payload.len(), 0xc0), payload].concat()
        }
    }
}

/// 生成长度前缀。`offset` 为 0x80（字节串）或 0xc0（列表）。
///
/// - 长度 ≤ 55：一个字节 `offset + 长度`
/// - 长度 > 55：`offset + 55 + 长度的字节数`，后跟大端序的长度（如 0x80 + 55 = 0xb7）
fn length_prefix(len: usize, offset: u8) -> Vec<u8> {
    if len <= 55 {
        vec![offset + len as u8]
    } else {
        let len_bytes = trim_leading_zeros(&len.to_be_bytes());
        [vec![offset + 55 + len_bytes.len() as u8], len_bytes].concat()
    }
}

/// 去掉大端序字节中的前导零（全零时返回空）。
fn trim_leading_zeros(bytes: &[u8]) -> Vec<u8> {
    let first_nonzero = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
    bytes[first_nonzero..].to_vec()
}

/// 把无符号整数转成 RLP 字节串条目：大端序、去掉前导零，0 表示为空串。
///
/// 例：0 → 空串，15 → `[0x0f]`，1024 → `[0x04, 0x00]`。
pub fn uint(value: u128) -> Item {
    // RLP 规定整数不能有前导零：否则同一个数会有多种编码，交易哈希就不唯一了
    Item::Bytes(trim_leading_zeros(&value.to_be_bytes()))
}

/// 把 RLP 字节完整解码为一个条目。
///
/// - 输入：RLP 字节，必须恰好是一个完整条目
/// - 输出：解码出的字节串或列表
/// - 错误：截断、末尾多余字节、非规范编码时返回 [`RlpError`]
pub fn decode(input: &[u8]) -> Result<Item, RlpError> {
    let (item, used) = parse(input)?;
    // 必须恰好消耗全部输入：多出来的字节可能是被拼接进来的其他数据
    if used != input.len() {
        return Err(RlpError::TrailingBytes);
    }
    Ok(item)
}

/// 从输入开头解析一个条目，返回该条目和它占用的字节数。
fn parse(input: &[u8]) -> Result<(Item, usize), RlpError> {
    let first = *input.first().ok_or(RlpError::Truncated)?;
    match first {
        // 0x00–0x7f：这个字节就是数据本身
        0x00..=0x7f => Ok((Item::Bytes(vec![first]), 1)),
        // 0x80–0xbf：字节串
        0x80..=0xbf => {
            let (header, len) = payload_bounds(input, 0x80)?;
            let bytes = input[header..header + len].to_vec();
            // 单个 < 0x80 的字节必须直接编码，加了前缀就是非规范编码
            if len == 1 && bytes[0] < 0x80 {
                return Err(RlpError::NonCanonical);
            }
            Ok((Item::Bytes(bytes), header + len))
        }
        // 0xc0–0xff：列表。在列表内容范围内逐个解析元素，元素不能越过列表的边界
        _ => {
            let (header, len) = payload_bounds(input, 0xc0)?;
            let payload = &input[header..header + len];
            let mut items = Vec::new();
            let mut pos = 0;
            while pos < payload.len() {
                let (item, used) = parse(&payload[pos..])?;
                items.push(item);
                pos += used;
            }
            Ok((Item::List(items), header + len))
        }
    }
}

/// 解析前缀，返回（前缀占用的字节数，内容长度），并检查输入足够长、长度编码规范。
fn payload_bounds(input: &[u8], offset: u8) -> Result<(usize, usize), RlpError> {
    let short = (input[0] - offset) as usize;
    let (header, len) = if short <= 55 {
        (1, short)
    } else {
        // 长格式：前缀之后的 (short - 55) 个字节是大端序的长度
        let n = short - 55;
        let len_bytes = input.get(1..1 + n).ok_or(RlpError::Truncated)?;
        // 长度本身不能有前导零；长度 ≤ 55 时必须用短格式
        if len_bytes[0] == 0 {
            return Err(RlpError::NonCanonical);
        }
        let len = len_bytes
            .iter()
            .try_fold(0usize, |acc, &b| {
                acc.checked_mul(256).map(|v| v + b as usize)
            })
            .ok_or(RlpError::Truncated)?;
        if len <= 55 {
            return Err(RlpError::NonCanonical);
        }
        (1 + n, len)
    };
    // 用 checked_add 防止恶意的超大长度导致溢出
    match header.checked_add(len) {
        Some(end) if end <= input.len() => Ok((header, len)),
        _ => Err(RlpError::Truncated),
    }
}

/// 把字节串条目解析为无符号整数（`uint` 的逆运算）。
///
/// - 错误：条目是列表、有前导零（非规范）、超过 16 字节时返回 [`RlpError`]
pub fn to_uint(item: &Item) -> Result<u128, RlpError> {
    let Item::Bytes(bytes) = item else {
        return Err(RlpError::UnexpectedType);
    };
    if bytes.len() > 16 {
        return Err(RlpError::IntegerOverflow);
    }
    // 前导零是非规范的：整数 255 只能编码为 [0xff]，不能是 [0x00, 0xff]
    if bytes.first() == Some(&0) {
        return Err(RlpError::NonCanonical);
    }
    Ok(bytes.iter().fold(0u128, |acc, &b| (acc << 8) | b as u128))
}

/// 测试：对应 OpenSpec 规格 `eth-transaction` 中的 RLP 场景。
#[cfg(test)]
mod tests {
    use super::*;

    /// 测试辅助：构造字节串条目。
    fn b(s: &[u8]) -> Item {
        Item::Bytes(s.to_vec())
    }

    /// 测试辅助：编码并转成十六进制字符串，方便与对照数据比较。
    fn enc(item: &Item) -> String {
        hex::encode(encode(item))
    }

    /// 规则：短字节串加 0x80+长度前缀，空串为 0x80，空列表为 0xc0，列表加 0xc0+总长度前缀。
    /// 数据：以太坊 RLP 规范示例，并用 Python `rlp` 5.0.0 核对。
    #[test]
    fn encodes_spec_examples() {
        assert_eq!(enc(&b(b"")), "80");
        assert_eq!(enc(&b(b"dog")), "83646f67");
        assert_eq!(
            enc(&Item::List(vec![b(b"cat"), b(b"dog")])),
            "c88363617483646f67"
        );
        assert_eq!(enc(&Item::List(vec![])), "c0");
    }

    /// 规则：整数按去掉前导零的大端序字节串编码；0 是空串（0x80），小于 0x80 的单字节原样输出。
    /// 数据：以太坊 RLP 规范示例（0、15、1024），Python `rlp` 5.0.0 核对。
    #[test]
    fn encodes_integers() {
        assert_eq!(enc(&uint(0)), "80");
        assert_eq!(enc(&uint(15)), "0f");
        assert_eq!(enc(&uint(1024)), "820400");
    }

    /// 规则：超过 55 字节的串使用长格式：0xb7 + 长度的字节数，再跟长度本身。
    /// 数据：RLP 规范中 56 字节的示例字符串，期望前缀 b8 38（0x38 = 56）。
    #[test]
    fn encodes_long_string() {
        let text = b"Lorem ipsum dolor sit amet, consectetur adipisicing elit";
        assert_eq!(text.len(), 56);
        assert_eq!(enc(&b(text)), format!("b838{}", hex::encode(text)));
    }

    /// 规则：列表可以任意嵌套，每一层都按自身总长度加前缀。
    /// 数据：RLP 规范中"集合论表示"的 3 示例 [ [], [[]], [ [], [[]] ] ]。
    #[test]
    fn encodes_nested_lists() {
        let empty = || Item::List(vec![]);
        let one = || Item::List(vec![empty()]);
        let item = Item::List(vec![empty(), one(), Item::List(vec![empty(), one()])]);
        assert_eq!(enc(&item), "c7c0c1c0c3c0c1c0");
    }

    /// 测试辅助：解码十六进制字符串表示的 RLP 字节。
    fn dec(hex_str: &str) -> Result<Item, RlpError> {
        decode(&hex::decode(hex_str).unwrap())
    }

    /// 规则：解码后再编码必须得到原字节（编码与解码互为逆运算）。
    /// 数据：上面编码测试中用到的全部规范示例的编码结果。
    #[test]
    fn decode_roundtrip() {
        let long = format!(
            "b838{}",
            hex::encode(b"Lorem ipsum dolor sit amet, consectetur adipisicing elit")
        );
        for h in [
            "80",
            "83646f67",
            "c88363617483646f67",
            "c0",
            "0f",
            "820400",
            "c7c0c1c0c3c0c1c0",
            &long,
        ] {
            assert_eq!(hex::encode(encode(&dec(h).unwrap())), h);
        }
    }

    /// 规则：前缀声明的长度超过剩余字节时报 Truncated；完整条目后还有字节时报 TrailingBytes。
    /// 数据：`dog` 的编码 83646f67 去掉最后一个字节 / 多加一个字节。
    #[test]
    fn decode_rejects_truncated_and_trailing() {
        assert_eq!(dec("83646f"), Err(RlpError::Truncated));
        assert_eq!(dec("83646f6700"), Err(RlpError::TrailingBytes));
    }

    /// 规则：拒绝非规范编码——同一个值只能有一种编码，否则交易哈希不唯一。
    /// 数据：8100（单字节 0x00 本应直接写 00）；b803646f67（3 字节串却用了长格式）。
    #[test]
    fn decode_rejects_non_canonical() {
        assert_eq!(dec("8100"), Err(RlpError::NonCanonical));
        assert_eq!(dec("b803646f67"), Err(RlpError::NonCanonical));
    }

    /// 规则：整数解析是 uint 的逆运算，并拒绝前导零与超过 u128 的值。
    /// 数据：1024 的编码 820400；带前导零的 8200ff；17 字节的整数。
    #[test]
    fn integer_roundtrip_and_errors() {
        assert_eq!(to_uint(&uint(1024)), Ok(1024));
        assert_eq!(to_uint(&uint(0)), Ok(0));
        assert_eq!(
            to_uint(&dec("8200ff").unwrap()),
            Err(RlpError::NonCanonical)
        );
        assert_eq!(
            to_uint(&Item::Bytes(vec![1; 17])),
            Err(RlpError::IntegerOverflow)
        );
        assert_eq!(to_uint(&Item::List(vec![])), Err(RlpError::UnexpectedType));
    }
}
