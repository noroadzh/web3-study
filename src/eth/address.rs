//! 练习 1：私钥 → 以太坊地址

use k256::elliptic_curve::sec1::ToSec1Point;
use k256::elliptic_curve::Generate;
use k256::SecretKey;
use sha3::{Digest, Keccak256};
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum AddressError {
    /// 私钥不在 secp256k1 曲线阶范围 [1, n-1] 内
    InvalidPrivateKey,
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::InvalidPrivateKey => write!(f, "无效私钥：必须在 [1, n-1] 范围内"),
        }
    }
}

impl std::error::Error for AddressError {}

/// 私钥 → 未压缩公钥（65 字节：0x04 || X || Y）
pub fn public_key_from_private(private_key: &[u8; 32]) -> Result<[u8; 65], AddressError> {
    // k256 构造私钥时会校验范围 [1, n-1]
    let secret = SecretKey::from_slice(private_key).map_err(|_| AddressError::InvalidPrivateKey)?;
    // 公钥 = 私钥 × 曲线基点 G；false 表示不压缩，输出 0x04 || X || Y
    let point = secret.public_key().to_sec1_point(false);
    Ok(point.as_bytes().try_into().expect("未压缩公钥固定 65 字节"))
}

/// 公钥 → 地址：去掉 0x04 前缀，对 64 字节做 Keccak-256，取后 20 字节
pub fn address_from_public(public_key: &[u8; 65]) -> [u8; 20] {
    let hash = Keccak256::digest(&public_key[1..]);
    hash[12..].try_into().expect("32 字节哈希的后 20 字节")
}

/// 20 字节地址 → EIP-55 校验和格式（0x + 大小写混排的 40 位十六进制）
pub fn to_checksum(address: &[u8; 20]) -> String {
    let lower = hex::encode(address);
    // 注意：哈希的是 40 个小写十六进制字符的 ASCII，而不是 20 个原始字节
    let hash = Keccak256::digest(lower.as_bytes());
    let mut out = String::from("0x");
    for (i, c) in lower.chars().enumerate() {
        // 第 i 个字符对应哈希的第 i 个半字节（每字节拆成高 4 位、低 4 位）
        let nibble = if i % 2 == 0 {
            hash[i / 2] >> 4
        } else {
            hash[i / 2] & 0x0f
        };
        out.push(if nibble >= 8 {
            c.to_ascii_uppercase()
        } else {
            c
        });
    }
    out
}

/// 用操作系统的安全随机数生成一个有效私钥
pub fn generate_private_key() -> [u8; 32] {
    SecretKey::generate().to_bytes().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h32(s: &str) -> [u8; 32] {
        hex::decode(s.trim_start_matches("0x"))
            .unwrap()
            .try_into()
            .unwrap()
    }

    #[test]
    fn rejects_zero_private_key() {
        assert_eq!(
            public_key_from_private(&[0u8; 32]),
            Err(AddressError::InvalidPrivateKey)
        );
    }

    #[test]
    fn rejects_private_key_equal_to_curve_order() {
        let n = h32("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141");
        assert_eq!(
            public_key_from_private(&n),
            Err(AddressError::InvalidPrivateKey)
        );
    }

    #[test]
    fn rejects_private_key_above_curve_order() {
        assert_eq!(
            public_key_from_private(&[0xff; 32]),
            Err(AddressError::InvalidPrivateKey)
        );
    }

    const HARDHAT_0_KEY: &str = "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";

    #[test]
    fn public_key_is_65_bytes_with_0x04_prefix() {
        let pk = public_key_from_private(&h32(HARDHAT_0_KEY)).unwrap();
        assert_eq!(pk.len(), 65);
        assert_eq!(pk[0], 0x04);
    }

    #[test]
    fn public_key_derivation_is_deterministic() {
        let key = h32(HARDHAT_0_KEY);
        assert_eq!(public_key_from_private(&key), public_key_from_private(&key));
    }

    #[test]
    fn checksum_matches_eip55_spec_examples() {
        // EIP-55 规范给出的示例：大小写混排、全大写、全小写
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

    fn address_of(private_key_hex: &str) -> String {
        let pk = public_key_from_private(&h32(private_key_hex)).unwrap();
        to_checksum(&address_from_public(&pk))
    }

    #[test]
    fn hardhat_account_0_address() {
        assert_eq!(
            address_of(HARDHAT_0_KEY),
            "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"
        );
    }

    #[test]
    fn ethereum_docs_example_address() {
        assert_eq!(
            address_of("4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318"),
            "0x2c7536E3605D9C16a7a3D7b1898e529396a65c23"
        );
    }

    #[test]
    fn generated_key_yields_valid_checksum_address() {
        let key = generate_private_key();
        let pk = public_key_from_private(&key).expect("生成的私钥必须有效");
        let addr = to_checksum(&address_from_public(&pk));
        assert_eq!(addr.len(), 42);
        assert!(addr.starts_with("0x") && addr[2..].chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn generated_keys_differ() {
        assert_ne!(generate_private_key(), generate_private_key());
    }
}
