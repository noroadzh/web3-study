//! # 练习 6：结构化数据签名（EIP-712）
//!
//! 学什么：让用户签"一份结构化的订单"而不是一段文字——钱包能逐字段展示（订单号、金额、截止时间），
//! 服务器和合约能精确验证每个字段。
//!
//! ```text
//! 签名摘要 = Keccak256( 0x19 ‖ 0x01 ‖ 域分隔符 ‖ 结构体哈希 )
//!   域分隔符   = 哈希(应用名、版本、链 ID、合约地址)      ← 签名只在这个应用、这条链上有效
//!   结构体哈希 = Keccak256(类型哈希 ‖ 字段1 ‖ 字段2 …)    ← 每个字段编码成 32 字节
//! ```
//!
//! 签名与恢复复用练习 3，32 字节编码复用练习 4。
//!
//! 演示：`cargo run -p ex06-eth-eip712 --example demo`
//! 测试：`cargo test -p ex06-eth-eip712`
//! 笔记：本文件夹的 `README.md`

use sha3::{Digest, Keccak256};

/// 域类型字符串：EIP712Domain 的四个常用字段。
pub const DOMAIN_TYPE: &str =
    "EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)";

/// 结构体字段的值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// uint256（≤ u128），按 ABI 编码为 32 字节。
    Uint(u128),
    /// address，左侧补零为 32 字节。
    Address([u8; 20]),
    /// string，编码为 Keccak256(UTF-8 内容)。
    String(String),
    /// 嵌套结构体，编码为它的结构体哈希（由调用者先算好）。
    Struct([u8; 32]),
}

/// 计算类型哈希：Keccak-256(类型字符串)。
///
/// 类型字符串形如 `Person(string name,address wallet)`；若引用了其他结构体，
/// 被引用的类型定义按名称字母序追加在末尾，如
/// `Mail(Person from,Person to,string contents)Person(string name,address wallet)`。
pub fn type_hash(type_string: &str) -> [u8; 32] {
    // 类型哈希把"字段名、字段类型、字段顺序"都固定下来：同样的值换个字段名或顺序，签名就不同
    keccak(type_string.as_bytes())
}

/// Keccak-256 的简写。
fn keccak(data: &[u8]) -> [u8; 32] {
    Keccak256::digest(data).into()
}

/// 计算结构体哈希：Keccak256(类型哈希 ‖ 各字段的 32 字节编码)。
///
/// - 输入：类型哈希、按定义顺序排列的字段值
/// - 输出：32 字节结构体哈希
pub fn hash_struct(type_hash: &[u8; 32], fields: &[Value]) -> [u8; 32] {
    let mut buf = type_hash.to_vec();
    for field in fields {
        // 每个字段都编码成恰好 32 字节，所以整个编码没有歧义、也无需长度前缀
        let word = match field {
            Value::Uint(v) => ex04_eth_abi::uint_word(*v),
            Value::Address(a) => ex04_eth_abi::address_word(a),
            // 变长的 string 先哈希成 32 字节；签名者在钱包里看到的是原文，签的是它的哈希
            Value::String(text) => keccak(text.as_bytes()),
            // 嵌套结构体用它自己的结构体哈希代替，递归地把整棵结构压成 32 字节
            Value::Struct(hash) => *hash,
        };
        buf.extend(word);
    }
    keccak(&buf)
}

/// EIP-712 域：把签名绑定到具体的应用、版本、链和合约。
#[derive(Debug, Clone)]
pub struct Domain {
    /// 应用名称，如 "Web3 Shop"。
    pub name: String,
    /// 版本号；应用升级签名格式时改它，旧签名随之失效。
    pub version: String,
    /// 链 ID：防止测试网签的订单被拿到主网使用。
    pub chain_id: u64,
    /// 验证签名的合约地址：防止签给 A 合约的数据被 B 合约使用。
    pub verifying_contract: [u8; 20],
}

impl Domain {
    /// 计算域分隔符（域本身也是一个结构体，用同样的规则哈希）。
    pub fn separator(&self) -> [u8; 32] {
        hash_struct(
            &type_hash(DOMAIN_TYPE),
            &[
                Value::String(self.name.clone()),
                Value::String(self.version.clone()),
                Value::Uint(self.chain_id as u128),
                Value::Address(self.verifying_contract),
            ],
        )
    }
}

/// 计算签名摘要：Keccak256(0x19 ‖ 0x01 ‖ 域分隔符 ‖ 结构体哈希)。
pub fn digest(domain_separator: &[u8; 32], struct_hash: &[u8; 32]) -> [u8; 32] {
    // 0x19 与练习 2 的 EIP-191 同源，保证签名数据不可能是一笔合法交易；
    // 0x01 是 EIP-191 为"结构化数据"分配的版本号（个人消息用的是 0x45，即字母 E）
    let mut buf = vec![0x19, 0x01];
    buf.extend(domain_separator);
    buf.extend(struct_hash);
    keccak(&buf)
}

/// 恢复签名者时可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum Eip712Error {
    /// 签名不是 65 字节。
    InvalidLength,
    /// v 不是 27 或 28。
    InvalidV,
    /// 签名非法（r/s 超出范围、高 s 值或无法恢复）。
    InvalidSignature,
}

/// 用私钥对签名摘要签名，输出 65 字节 r‖s‖v（v 为 27 或 28，与钱包 `eth_signTypedData_v4` 一致）。
///
/// - 错误：私钥无效时返回 `None`
pub fn sign_digest(private_key: &[u8; 32], digest: &[u8; 32]) -> Option<[u8; 65]> {
    // 摘要已经是 32 字节哈希，直接用练习 3 的"对哈希签名"（RFC 6979 + 低 s）
    let (rs, recovery_id) = ex03_eth_transaction::sign_hash(private_key, digest).ok()?;
    let mut out = [0u8; 65];
    out[..64].copy_from_slice(&rs);
    // 与个人消息签名一样，v = 恢复 ID + 27
    out[64] = recovery_id + 27;
    Some(out)
}

/// 由签名摘要与签名恢复签名者地址。
///
/// - 错误：签名长度、v 或内容非法时返回 [`Eip712Error`]
pub fn recover_digest(digest: &[u8; 32], signature: &[u8]) -> Result<[u8; 20], Eip712Error> {
    let signature: &[u8; 65] = signature
        .try_into()
        .map_err(|_| Eip712Error::InvalidLength)?;
    let recovery_id = match signature[64] {
        27 | 28 => signature[64] - 27,
        _ => return Err(Eip712Error::InvalidV),
    };
    let rs: &[u8; 64] = signature[..64].try_into().expect("64 字节");
    // 练习 3 的恢复函数会拒绝高 s 值与非法 r/s
    ex03_eth_transaction::recover_from_hash(digest, rs, recovery_id)
        .map_err(|_| Eip712Error::InvalidSignature)
}

/// 商城订单类型字符串（作为"为自己的业务定义 EIP-712 结构体"的范例）。
pub const ORDER_TYPE: &str =
    "Order(uint256 orderId,address buyer,address token,uint256 amount,uint256 deadline)";

/// 商城订单：用户签名确认"我要用某代币为这个订单支付多少，在什么时间前有效"。
#[derive(Debug, Clone)]
pub struct Order {
    /// 订单号。
    pub order_id: u128,
    /// 买家地址（签名者）。
    pub buyer: [u8; 20],
    /// 支付使用的代币合约地址。
    pub token: [u8; 20],
    /// 支付金额（代币最小单位）。
    pub amount: u128,
    /// 截止时间（Unix 秒），过期的签名不再接受，防止被长期挪用。
    pub deadline: u128,
}

impl Order {
    /// 计算订单的结构体哈希。
    pub fn struct_hash(&self) -> [u8; 32] {
        // 字段顺序必须与 ORDER_TYPE 中的定义完全一致
        hash_struct(
            &type_hash(ORDER_TYPE),
            &[
                Value::Uint(self.order_id),
                Value::Address(self.buyer),
                Value::Address(self.token),
                Value::Uint(self.amount),
                Value::Uint(self.deadline),
            ],
        )
    }
}

/// 测试：对应 OpenSpec 规格 `eth-eip712`。Mail 数据来自 EIP-712 规范原文，订单数据由 eth-account 0.14.0 生成。
#[cfg(test)]
mod tests {
    use super::*;

    /// Person 类型字符串（EIP-712 规范示例）。
    const PERSON_TYPE: &str = "Person(string name,address wallet)";
    /// Mail 类型字符串：引用了 Person，所以末尾追加 Person 的定义。
    const MAIL_TYPE: &str =
        "Mail(Person from,Person to,string contents)Person(string name,address wallet)";

    /// 测试辅助：十六进制 → 定长字节数组。
    fn arr<const N: usize>(s: &str) -> [u8; N] {
        hex::decode(s.trim_start_matches("0x"))
            .unwrap()
            .try_into()
            .unwrap()
    }

    /// 测试辅助：EIP-712 规范示例的 Ether Mail 域。
    fn mail_domain() -> Domain {
        Domain {
            name: "Ether Mail".into(),
            version: "1".into(),
            chain_id: 1,
            verifying_contract: arr("CcCCccccCCCCcCCCCCCcCcCccCcCCCcCcccccccC"),
        }
    }

    /// 测试辅助：规范示例 Mail 的结构体哈希（先算两个 Person，再作为嵌套字段）。
    fn mail_hash() -> [u8; 32] {
        let person = |name: &str, wallet: &str| {
            hash_struct(
                &type_hash(PERSON_TYPE),
                &[Value::String(name.into()), Value::Address(arr(wallet))],
            )
        };
        let from = person("Cow", "CD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826");
        let to = person("Bob", "bBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB");
        hash_struct(
            &type_hash(MAIL_TYPE),
            &[
                Value::Struct(from),
                Value::Struct(to),
                Value::String("Hello, Bob!".into()),
            ],
        )
    }

    /// 测试辅助：商城订单示例（Hardhat 账户 #0 用 100 USDT 支付订单 1001，2026-01-01 前有效）。
    fn sample_order() -> Order {
        Order {
            order_id: 1001,
            buyer: arr("f39Fd6e51aad88F6F4ce6aB8827279cffFb92266"),
            token: arr("dAC17F958D2ee523a2206206994597C13D831ec7"),
            amount: 100_000_000,
            deadline: 1_767_225_600,
        }
    }

    /// 测试辅助：商城的 EIP-712 域（本地链 31337，合约地址为 Anvil 上第一个部署的合约地址）。
    fn shop_domain(chain_id: u64) -> Domain {
        Domain {
            name: "Web3 Shop".into(),
            version: "1".into(),
            chain_id,
            verifying_contract: arr("5FbDB2315678afecb367f032d93F642f64180aa3"),
        }
    }

    /// 规则：类型哈希 = Keccak256(类型字符串)；引用的结构体定义追加在末尾。
    /// 数据：EIP-712 规范示例（Domain、Person、Mail）与订单类型，由 eth-utils keccak 核对。
    #[test]
    fn type_hashes() {
        assert_eq!(
            hex::encode(type_hash(DOMAIN_TYPE)),
            "8b73c3c69bb8fe3d512ecc4cf759cc79239f7b179b0ffacaa9a75d522b39400f"
        );
        assert_eq!(
            hex::encode(type_hash(PERSON_TYPE)),
            "b9d8c78acf9b987311de6c7b45bb6a9c8e1bf361fa7fd3467a2163f994c79500"
        );
        assert_eq!(
            hex::encode(type_hash(MAIL_TYPE)),
            "a0cedeb2dc280ba39b857546d74f5549c3a1d7bdc2dd96bf881f76108e23dac2"
        );
        assert_eq!(
            hex::encode(type_hash(ORDER_TYPE)),
            "dda11d5a5c8d52a860e4ad3947de5ce9e5619e98bf33c6a8d5fdc8684e0c7749"
        );
    }

    /// 规则：域分隔符 = 域结构体的哈希（name、version 先各自哈希）。
    /// 数据：EIP-712 规范示例 Ether Mail 域。
    #[test]
    fn mail_domain_separator() {
        assert_eq!(
            hex::encode(mail_domain().separator()),
            "f2cee375fa42b42143804025fc449deafd50cc031ca257e0b194a650a912090f"
        );
    }

    /// 规则：结构体哈希中 string 编码为内容的哈希，嵌套结构体编码为其结构体哈希。
    /// 数据：EIP-712 规范示例 Mail（含两个嵌套 Person）与商城订单（eth-account 0.14.0）。
    #[test]
    fn struct_hashes() {
        assert_eq!(
            hex::encode(mail_hash()),
            "c52c0ee5d84264471806290a3f2c4cecfc5490626bf912d01f240d7a274b371e"
        );
        assert_eq!(
            hex::encode(sample_order().struct_hash()),
            "13dd9e9744e13e978ce72a8d885e3ec35a1eb841a0deb50873f98751bdced4d9"
        );
    }

    /// 规则：签名摘要 = Keccak256(0x19 ‖ 0x01 ‖ 域分隔符 ‖ 结构体哈希)。
    /// 数据：EIP-712 规范示例 Mail 的摘要。
    #[test]
    fn mail_digest() {
        let d = digest(&mail_domain().separator(), &mail_hash());
        assert_eq!(
            hex::encode(d),
            "be609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2"
        );
    }

    /// 测试辅助：订单在指定链上的签名摘要。
    fn order_digest(order: &Order, chain_id: u64) -> [u8; 32] {
        digest(&shop_domain(chain_id).separator(), &order.struct_hash())
    }

    /// 测试辅助：Hardhat 账户 #0 的私钥（公开测试私钥）。
    fn hardhat_key() -> [u8; 32] {
        arr("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
    }

    /// 规则：对摘要签名得到 r‖s‖v，并能恢复出签名者。
    /// 数据：EIP-712 规范示例——私钥 Keccak256("cow")，签名与地址见规范原文（eth-account 0.14.0 复核）。
    #[test]
    fn mail_spec_signature() {
        let cow: [u8; 32] = keccak(b"cow");
        let d = digest(&mail_domain().separator(), &mail_hash());
        let signature = sign_digest(&cow, &d).unwrap();
        assert_eq!(hex::encode(signature), "4355c47d63924e8a72e509b65029052eb6c299d53a04e167c5775fd466751c9d07299936d304c153f6443dfa05f40ff007d72911b6f72307f996231605b915621c");
        let signer = recover_digest(&d, &signature).unwrap();
        assert_eq!(
            ex01_eth_address::to_checksum(&signer),
            "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826"
        );
    }

    /// 规则：商城订单的摘要与签名与独立实现一致。
    /// 数据：eth-account 0.14.0 用 Hardhat 账户 #0 签名 Web3 Shop 域（chainId 31337）下的 sample_order()。
    #[test]
    fn order_signature() {
        let d = order_digest(&sample_order(), 31337);
        assert_eq!(
            hex::encode(d),
            "4f91808b94a152da291ecfc82bbf008c8676f52c78f70de512204e5009b383f1"
        );
        let signature = sign_digest(&hardhat_key(), &d).unwrap();
        assert_eq!(hex::encode(signature), "eb5d9464f27333d9e2acd825a14f641f4894ccb8a8158dfdfd6d2819c5325e612474828fdb832be62c15e7b215cd8b4df6bb75ed0c20ce78eb2d889c9efcd7961b");
    }

    /// 规则：任何字段被篡改，原签名恢复出的就不是原签名者；换一条链，摘要就不同（防跨链重放）。
    /// 数据：sample_order() 的金额改为 1；域 chainId 由 31337 改为 1（换链后的摘要由 eth-account 0.14.0 算出）。
    #[test]
    fn tampering_and_chain_replay() {
        let signature = sign_digest(&hardhat_key(), &order_digest(&sample_order(), 31337)).unwrap();
        let mut cheap = sample_order();
        cheap.amount = 1;
        let signer = recover_digest(&order_digest(&cheap, 31337), &signature).unwrap();
        assert_ne!(
            ex01_eth_address::to_checksum(&signer),
            "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"
        );

        let mainnet = order_digest(&sample_order(), 1);
        assert_eq!(
            hex::encode(mainnet),
            "88b47b74362938f625c5293ebcb4afa6d2290243aa8180b15bd94c2309c27450"
        );
        assert_ne!(mainnet, order_digest(&sample_order(), 31337));
    }

    /// 规则：签名长度不是 65 或 v 不是 27/28 时返回错误。
    /// 数据：订单签名去掉最后一个字节；把 v 改为 29。
    #[test]
    fn rejects_malformed_signatures() {
        let d = order_digest(&sample_order(), 31337);
        let mut signature = sign_digest(&hardhat_key(), &d).unwrap();
        assert_eq!(
            recover_digest(&d, &signature[..64]),
            Err(Eip712Error::InvalidLength)
        );
        signature[64] = 29;
        assert_eq!(recover_digest(&d, &signature), Err(Eip712Error::InvalidV));
    }
}
