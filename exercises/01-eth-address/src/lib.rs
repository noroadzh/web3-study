//! # 练习 1：私钥 → 以太坊地址
//!
//! 学什么：一个以太坊钱包地址是怎样从私钥一步步推导出来的。
//!
//! ```text
//! 私钥(32 字节) → 公钥(65 字节) → Keccak-256(去掉 0x04 的 64 字节) → 取后 20 字节 → EIP-55 校验和地址
//! ```
//!
//! 以太坊、X Layer（OKB 所在链）、BSC、Polygon 等以太坊兼容链的地址规则完全相同。
//! 椭圆曲线运算与 Keccak-256 使用经过审计的库（`k256`、`sha3`），以太坊特有的推导规则全部手写。
//!
//! 演示：`cargo run -p ex01-eth-address --example demo`
//! 测试：`cargo test -p ex01-eth-address`
//! 笔记：本文件夹的 `README.md`

use k256::elliptic_curve::sec1::ToSec1Point;
use k256::elliptic_curve::Generate;
use k256::SecretKey;
use sha3::{Digest, Keccak256};
use std::fmt;

/// 地址推导过程中可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum AddressError {
    /// 私钥不在 secp256k1 曲线阶范围 [1, n-1] 内（例如全 0，或数值 ≥ n）。
    InvalidPrivateKey,
}

impl fmt::Display for AddressError {
    /// 输出给人看的中文错误信息。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::InvalidPrivateKey => write!(f, "无效私钥：必须在 [1, n-1] 范围内"),
        }
    }
}

// 实现标准错误 trait，便于和 `?`、`Box<dyn Error>` 等错误处理方式配合使用
impl std::error::Error for AddressError {}

/// 由私钥推导 secp256k1 未压缩公钥。
///
/// - 输入：32 字节私钥（大端序整数）
/// - 输出：65 字节公钥，格式为 `0x04 ‖ X(32 字节) ‖ Y(32 字节)`
/// - 错误：私钥为 0 或 ≥ 曲线阶 n 时返回 [`AddressError::InvalidPrivateKey`]
///
/// 同一私钥永远得到同一公钥；由公钥反推私钥在计算上不可行。
pub fn public_key_from_private(private_key: &[u8; 32]) -> Result<[u8; 65], AddressError> {
    // k256 构造私钥时会校验范围 [1, n-1]，不合法直接返回错误而不是 panic
    let secret = SecretKey::from_slice(private_key).map_err(|_| AddressError::InvalidPrivateKey)?;
    // 公钥 = 私钥 × 曲线基点 G；参数 false 表示不压缩，输出 0x04 || X || Y
    let point = secret.public_key().to_sec1_point(false);
    // expect 不会触发：未压缩格式的长度由 SEC1 标准固定为 65 字节
    Ok(point.as_bytes().try_into().expect("未压缩公钥固定 65 字节"))
}

/// 由公钥计算 20 字节的以太坊地址。
///
/// - 输入：[`public_key_from_private`] 得到的 65 字节未压缩公钥
/// - 输出：20 字节原始地址（尚未加 `0x` 和校验和，见 [`to_checksum`]）
pub fn address_from_public(public_key: &[u8; 65]) -> [u8; 20] {
    // 跳过第 0 个字节 0x04：它只是"未压缩格式"的标记，以太坊规定只对 X‖Y 共 64 字节做哈希
    // 必须用 Keccak-256 而不是标准 SHA3-256，两者填充规则不同，结果完全不一样
    let hash = Keccak256::digest(&public_key[1..]);
    // 32 字节哈希只保留后 20 字节（下标 12..32），160 位足以避免碰撞，地址也更短
    hash[12..].try_into().expect("32 字节哈希的后 20 字节")
}

/// 把 20 字节地址格式化为 EIP-55 校验和地址。
///
/// - 输入：20 字节原始地址
/// - 输出：`0x` 开头、40 位大小写混排的十六进制字符串，如 `0xf39Fd6e5...`
///
/// 大小写本身编码了校验信息：钱包收到地址时重新计算，输错一个字符几乎必然对不上。
pub fn to_checksum(address: &[u8; 20]) -> String {
    let lower = hex::encode(address);
    // 注意：哈希的输入是 40 个小写十六进制字符的 ASCII，而不是 20 个原始字节——这是常见错误
    let hash = Keccak256::digest(lower.as_bytes());
    let mut out = String::from("0x");
    for (i, c) in lower.chars().enumerate() {
        // 地址第 i 个字符对应哈希的第 i 个半字节（4 位）：
        // 每个哈希字节包含两个半字节，偶数位取高 4 位，奇数位取低 4 位
        let nibble = if i % 2 == 0 {
            hash[i / 2] >> 4
        } else {
            hash[i / 2] & 0x0f
        };
        // 半字节 ≥ 8（即最高位为 1）时字母大写；数字 0-9 调用 to_ascii_uppercase 不变
        out.push(if nibble >= 8 {
            c.to_ascii_uppercase()
        } else {
            c
        });
    }
    out
}

/// 用操作系统提供的密码学安全随机数生成一个有效私钥。
///
/// 输出的私钥一定在 [1, n-1] 范围内，可直接传给 [`public_key_from_private`]。
/// 绝不能用普通随机数（如按时间播种的 rand）生成私钥，否则可能被猜出。
pub fn generate_private_key() -> [u8; 32] {
    // Generate trait（k256 0.14 起）内部使用 getrandom 读取系统随机源
    SecretKey::generate().to_bytes().into()
}

/// 测试：每个测试对应 OpenSpec 主规格 `openspec/specs/eth-address/spec.md` 中的一个场景。
#[cfg(test)]
mod tests {
    use super::*;

    /// Hardhat / Anvil 本地开发链的公开测试账户 #0 的私钥（全世界公开，切勿存入真实资产）。
    const HARDHAT_0_KEY: &str = "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";

    /// 测试辅助：把 64 位十六进制字符串（可带 `0x`）解析为 32 字节数组，格式不对直接 panic。
    fn h32(s: &str) -> [u8; 32] {
        hex::decode(s.trim_start_matches("0x"))
            .unwrap()
            .try_into()
            .unwrap()
    }

    /// 测试辅助：私钥（十六进制）→ EIP-55 地址，串起完整推导流程。
    fn address_of(private_key_hex: &str) -> String {
        let pk = public_key_from_private(&h32(private_key_hex)).unwrap();
        to_checksum(&address_from_public(&pk))
    }

    /// 规则：全零私钥无效，必须返回错误而不是 panic。
    /// 数据：32 字节全 0（0 不在 [1, n-1] 范围内）。
    #[test]
    fn rejects_zero_private_key() {
        assert_eq!(
            public_key_from_private(&[0u8; 32]),
            Err(AddressError::InvalidPrivateKey)
        );
    }

    /// 规则：等于曲线阶 n 的私钥无效。
    /// 数据：secp256k1 曲线阶 n，来自 SEC 2 标准（比特币、以太坊共用此曲线）。
    #[test]
    fn rejects_private_key_equal_to_curve_order() {
        let n = h32("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141");
        assert_eq!(
            public_key_from_private(&n),
            Err(AddressError::InvalidPrivateKey)
        );
    }

    /// 规则：大于曲线阶 n 的私钥无效。
    /// 数据：32 字节全 0xFF（即 2²⁵⁶ - 1，大于 n）。
    #[test]
    fn rejects_private_key_above_curve_order() {
        assert_eq!(
            public_key_from_private(&[0xff; 32]),
            Err(AddressError::InvalidPrivateKey)
        );
    }

    /// 规则：未压缩公钥为 65 字节，首字节为 0x04。
    /// 数据：Hardhat 测试账户 #0。
    #[test]
    fn public_key_is_65_bytes_with_0x04_prefix() {
        let pk = public_key_from_private(&h32(HARDHAT_0_KEY)).unwrap();
        assert_eq!(pk.len(), 65);
        assert_eq!(pk[0], 0x04);
    }

    /// 规则：同一私钥两次推导得到完全相同的公钥。
    /// 数据：Hardhat 测试账户 #0。
    #[test]
    fn public_key_derivation_is_deterministic() {
        let key = h32(HARDHAT_0_KEY);
        assert_eq!(public_key_from_private(&key), public_key_from_private(&key));
    }

    /// 规则：EIP-55 校验和格式。
    /// 数据：EIP-55 规范原文给出的示例地址，涵盖大小写混排、全大写、全小写三种情况；
    /// 先把期望结果解码成原始字节，再看格式化后是否与期望逐字符一致。
    #[test]
    fn checksum_matches_eip55_spec_examples() {
        let cases = [
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
            "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
            "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
            "0x52908400098527886E0F7030069857D2E4169EE7",
            "0xde709f2102306220921060314715629080e2fb77",
        ];
        for expected in cases {
            let raw: [u8; 20] = hex::decode(&expected[2..]).unwrap().try_into().unwrap();
            assert_eq!(to_checksum(&raw), expected);
        }
    }

    /// 规则：完整推导"私钥 → 地址"与真实世界一致。
    /// 数据：Hardhat / Anvil 测试账户 #0，地址可在这些工具启动时的输出中看到。
    #[test]
    fn hardhat_account_0_address() {
        assert_eq!(
            address_of(HARDHAT_0_KEY),
            "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"
        );
    }

    /// 规则：完整推导"私钥 → 地址"与真实世界一致（第二个独立来源）。
    /// 数据：以太坊文档与 web3.js 文档中常用的示例账户。
    #[test]
    fn ethereum_docs_example_address() {
        assert_eq!(
            address_of("4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318"),
            "0x2c7536E3605D9C16a7a3D7b1898e529396a65c23"
        );
    }

    /// 规则：随机生成的私钥有效，并能推出格式合法的 EIP-55 地址（0x + 40 位十六进制）。
    /// 数据：运行时随机生成，每次不同。
    #[test]
    fn generated_key_yields_valid_checksum_address() {
        let key = generate_private_key();
        let pk = public_key_from_private(&key).expect("生成的私钥必须有效");
        let addr = to_checksum(&address_from_public(&pk));
        assert_eq!(addr.len(), 42);
        assert!(addr.starts_with("0x") && addr[2..].chars().all(|c| c.is_ascii_hexdigit()));
    }

    /// 规则：连续生成的两个私钥不相同（随机源确实在起作用）。
    /// 数据：运行时随机生成；两次相同的概率约为 1/2²⁵⁶，可视为不可能。
    #[test]
    fn generated_keys_differ() {
        assert_ne!(generate_private_key(), generate_private_key());
    }
}
