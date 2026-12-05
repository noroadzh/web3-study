//! # 练习 3：交易编码（RLP）、交易签名与交易哈希
//!
//! 学什么：转账时钱包到底签了什么、发出去的字节长什么样、区块浏览器上的"交易哈希"从哪来。
//!
//! ```text
//! 交易字段 → RLP 编码 → Keccak-256 = 签名哈希 → 私钥签名 → 带签名重新 RLP 编码 = 原始交易
//!                                                              └→ Keccak-256 = 交易哈希
//! ```
//!
//! 支持两种交易：传统交易（EIP-155，带链 ID）与 EIP-1559 交易（type 2，现在钱包默认用它）。
//! 签名的椭圆曲线数学用 `k256`，RLP 与交易格式全部手写。
//!
//! 演示：`cargo run -p ex03-eth-transaction --example demo`
//! 测试：`cargo test -p ex03-eth-transaction`
//! 笔记：本文件夹的 `README.md`

pub mod rlp;

use k256::ecdsa::{RecoveryId, Signature, SigningKey, VerifyingKey};
use rlp::Item;
use sha3::{Digest, Keccak256};
use std::fmt;

/// 交易签名、解析过程中可能出现的错误。
#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    /// 私钥不在 secp256k1 曲线阶范围 [1, n-1] 内。
    InvalidPrivateKey,
    /// 原始交易的 RLP 编码有误。
    Rlp(rlp::RlpError),
    /// 交易类型不支持，或字段数量、字段类型不对。
    InvalidTransaction,
    /// 签名非法：r/s 超出范围、s 位于高半区或无法恢复公钥。
    InvalidSignature,
}

impl fmt::Display for TxError {
    /// 输出给人看的中文错误信息。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TxError::InvalidPrivateKey => write!(f, "无效私钥"),
            TxError::Rlp(e) => write!(f, "RLP 编码错误：{e:?}"),
            TxError::InvalidTransaction => write!(f, "交易格式不支持或字段不对"),
            TxError::InvalidSignature => write!(f, "签名非法"),
        }
    }
}

// 实现标准错误 trait，便于和 `?`、`Box<dyn Error>` 等错误处理方式配合使用
impl std::error::Error for TxError {}

impl From<rlp::RlpError> for TxError {
    /// 让 RLP 解码错误可以用 `?` 直接转换为交易错误。
    fn from(e: rlp::RlpError) -> Self {
        TxError::Rlp(e)
    }
}

/// 对 32 字节哈希做可恢复的 ECDSA 签名（不加任何前缀，交易与 EIP-712 都用它）。
///
/// - 输入：32 字节私钥、32 字节哈希
/// - 输出：(r‖s 共 64 字节, 恢复 ID 0 或 1)；s 已规范到低半区（EIP-2）
/// - 错误：私钥无效时返回 [`TxError::InvalidPrivateKey`]
pub fn sign_hash(private_key: &[u8; 32], hash: &[u8; 32]) -> Result<([u8; 64], u8), TxError> {
    let key = SigningKey::from_slice(private_key).map_err(|_| TxError::InvalidPrivateKey)?;
    // RFC 6979 确定性签名：同一私钥签同一哈希永远得到同一结果
    let (signature, recovery_id) = key.sign_prehash_recoverable(hash);
    Ok((signature.to_bytes().into(), recovery_id.to_byte()))
}

/// 地址字段的 RLP 条目：有接收方时为 20 字节地址，创建合约时为空串。
fn to_item(to: &Option<[u8; 20]>) -> Item {
    Item::Bytes(to.map(|a| a.to_vec()).unwrap_or_default())
}

/// 把 32 字节的 r 或 s 作为 RLP 整数条目：必须去掉前导零。
///
/// r、s 在 RLP 里是整数而不是定长 32 字节；约 1/256 的签名 r 或 s 以 0x00 开头，
/// 若直接按 32 字节写入，就是非规范编码，节点会拒绝这笔交易。
fn scalar_item(bytes: &[u8]) -> Item {
    let first_nonzero = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
    Item::Bytes(bytes[first_nonzero..].to_vec())
}

/// 传统交易（type 0），按 EIP-155 把链 ID 纳入签名，防止跨链重放。
#[derive(Debug, Clone)]
pub struct LegacyTx {
    /// 发送者已发出的交易数，从 0 开始；同一个 nonce 只能上链一次，防止交易被重复执行。
    pub nonce: u64,
    /// 每单位 gas 愿意支付的价格（wei）。
    pub gas_price: u128,
    /// 本交易最多消耗的 gas 数量（普通转账固定 21000）。
    pub gas_limit: u64,
    /// 接收方地址；`None` 表示创建合约。
    pub to: Option<[u8; 20]>,
    /// 转账金额（wei，1 ETH = 10¹⁸ wei）。
    pub value: u128,
    /// 调用数据：普通转账为空，调用合约时是函数选择器 + 参数（见练习 4）。
    pub data: Vec<u8>,
    /// 链 ID：以太坊主网 1，Anvil/Hardhat 本地链 31337。
    pub chain_id: u64,
}

impl LegacyTx {
    /// 计算签名哈希：Keccak256(RLP([nonce, gasPrice, gas, to, value, data, chainId, 0, 0]))。
    pub fn signing_hash(&self) -> [u8; 32] {
        // EIP-155：在原来 6 个字段后追加 chainId, 0, 0 再签名。签名因此绑定了链 ID，
        // 同一笔签好的交易拿到另一条链（如测试网 → 主网）上广播会被拒绝
        let mut fields = self.base_fields();
        fields.extend([rlp::uint(self.chain_id as u128), rlp::uint(0), rlp::uint(0)]);
        Keccak256::digest(rlp::encode(&Item::List(fields))).into()
    }

    /// 6 个基础字段：nonce, gasPrice, gas, to, value, data（签名前后都要用）。
    fn base_fields(&self) -> Vec<Item> {
        vec![
            rlp::uint(self.nonce as u128),
            rlp::uint(self.gas_price),
            rlp::uint(self.gas_limit as u128),
            to_item(&self.to),
            rlp::uint(self.value),
            Item::Bytes(self.data.clone()),
        ]
    }

    /// 用私钥签名，返回可直接广播的原始交易字节 RLP([nonce, gasPrice, gas, to, value, data, v, r, s])。
    ///
    /// - 错误：私钥无效时返回 [`TxError::InvalidPrivateKey`]
    pub fn sign(&self, private_key: &[u8; 32]) -> Result<Vec<u8>, TxError> {
        let (rs, recovery_id) = sign_hash(private_key, &self.signing_hash())?;
        // EIP-155 的 v：把链 ID 编进 v，验证方由 v 反推出 chainId 和恢复 ID
        let v = self.chain_id as u128 * 2 + 35 + recovery_id as u128;
        let mut fields = self.base_fields();
        fields.extend([rlp::uint(v), scalar_item(&rs[..32]), scalar_item(&rs[32..])]);
        Ok(rlp::encode(&Item::List(fields)))
    }
}

/// EIP-1559 交易的类型字节。
const TYPE_EIP1559: u8 = 0x02;

/// EIP-1559 交易（type 2）：手续费拆成"基础费 + 小费"，是现在钱包的默认交易格式。
#[derive(Debug, Clone)]
pub struct Eip1559Tx {
    /// 链 ID（EIP-1559 交易直接把它作为第一个字段，不再塞进 v）。
    pub chain_id: u64,
    /// 发送者已发出的交易数，防止交易被重复执行。
    pub nonce: u64,
    /// 愿意额外付给出块者的小费上限（wei/gas）。
    pub max_priority_fee_per_gas: u128,
    /// 每单位 gas 总共愿意付的上限（wei/gas）；实际支付 = min(上限, 基础费 + 小费)。
    pub max_fee_per_gas: u128,
    /// 本交易最多消耗的 gas 数量。
    pub gas_limit: u64,
    /// 接收方地址；`None` 表示创建合约。
    pub to: Option<[u8; 20]>,
    /// 转账金额（wei）。
    pub value: u128,
    /// 调用数据。
    pub data: Vec<u8>,
}

impl Eip1559Tx {
    /// 计算签名哈希：Keccak256(0x02 ‖ RLP([chainId, nonce, maxPriorityFee, maxFee, gas, to, value, data, accessList]))。
    pub fn signing_hash(&self) -> [u8; 32] {
        // 类型字节 0x02 也参与签名，这样签名不可能被挪用到其他类型的交易上
        let payload = rlp::encode(&Item::List(self.fields()));
        Keccak256::digest([&[TYPE_EIP1559][..], &payload].concat()).into()
    }

    /// 签名前的 9 个字段；accessList（预先声明要访问的合约存储）本练习固定为空列表。
    fn fields(&self) -> Vec<Item> {
        vec![
            rlp::uint(self.chain_id as u128),
            rlp::uint(self.nonce as u128),
            rlp::uint(self.max_priority_fee_per_gas),
            rlp::uint(self.max_fee_per_gas),
            rlp::uint(self.gas_limit as u128),
            to_item(&self.to),
            rlp::uint(self.value),
            Item::Bytes(self.data.clone()),
            Item::List(vec![]),
        ]
    }

    /// 用私钥签名，返回原始交易字节 0x02 ‖ RLP([..., accessList, yParity, r, s])。
    ///
    /// - 错误：私钥无效时返回 [`TxError::InvalidPrivateKey`]
    pub fn sign(&self, private_key: &[u8; 32]) -> Result<Vec<u8>, TxError> {
        let (rs, recovery_id) = sign_hash(private_key, &self.signing_hash())?;
        let mut fields = self.fields();
        // EIP-1559 直接存恢复 ID（叫 yParity，0 或 1），不再像传统交易那样加 27 或编入链 ID
        fields.extend([
            rlp::uint(recovery_id as u128),
            scalar_item(&rs[..32]),
            scalar_item(&rs[32..]),
        ]);
        // EIP-2718 类型化交易信封：类型字节 ‖ RLP 内容。传统交易以 ≥ 0xc0 的列表前缀开头，
        // 而类型字节 ≤ 0x7f，节点看第一个字节就能分辨交易类型
        Ok([&[TYPE_EIP1559][..], &rlp::encode(&Item::List(fields))].concat())
    }
}

/// 交易哈希 = 原始交易字节的 Keccak-256（区块浏览器上显示的就是它）。
pub fn tx_hash(raw: &[u8]) -> [u8; 32] {
    // 哈希的是"带签名"的完整字节，所以交易哈希只有签名后才确定
    Keccak256::digest(raw).into()
}

/// 由 32 字节哈希和签名恢复签名者地址（`sign_hash` 的逆运算）。
///
/// - 输入：哈希、r‖s（64 字节）、恢复 ID（0 或 1）
/// - 输出：签名者的 20 字节地址
/// - 错误：r/s 非法、s 位于高半区、无法恢复时返回 [`TxError::InvalidSignature`]
pub fn recover_from_hash(
    hash: &[u8; 32],
    rs: &[u8; 64],
    recovery_id: u8,
) -> Result<[u8; 20], TxError> {
    // r、s 必须在 [1, n-1] 内
    let signature = Signature::from_slice(rs).map_err(|_| TxError::InvalidSignature)?;
    // EIP-2：交易签名必须是低 s，否则 (r, n-s) 也能通过，同一笔交易就有两个不同的哈希
    if signature.normalize_s() != signature {
        return Err(TxError::InvalidSignature);
    }
    // 以太坊只使用恢复 ID 0、1
    let recovery_id = match recovery_id {
        0 | 1 => RecoveryId::from_byte(recovery_id).expect("0 或 1 一定合法"),
        _ => return Err(TxError::InvalidSignature),
    };
    let key = VerifyingKey::recover_from_prehash(hash, &signature, recovery_id)
        .map_err(|_| TxError::InvalidSignature)?;
    let public_key: [u8; 65] = key
        .to_sec1_point(false)
        .as_bytes()
        .try_into()
        .expect("未压缩公钥固定 65 字节");
    Ok(ex01_eth_address::address_from_public(&public_key))
}

/// 由原始交易字节（传统交易或 EIP-1559 交易）恢复发送者地址。
///
/// - 错误：RLP 有误返回 [`TxError::Rlp`]；类型或字段不对返回 [`TxError::InvalidTransaction`]；
///   签名非法返回 [`TxError::InvalidSignature`]
pub fn recover_sender(raw: &[u8]) -> Result<[u8; 20], TxError> {
    let first = *raw.first().ok_or(rlp::RlpError::Truncated)?;
    // 第一个字节决定交易类型：≥ 0xc0 是 RLP 列表（传统交易），0x02 是 EIP-1559
    let (hash, rs, recovery_id) = if first >= 0xc0 {
        let fields = expect_list(rlp::decode(raw)?, 9)?;
        let v = rlp::to_uint(&fields[6])?;
        // 由 v 反推链 ID 和恢复 ID：EIP-155 下 v = chainId × 2 + 35 + 恢复 ID；
        // v 为 27/28 是 EIP-155 之前的旧交易，签名数据里没有链 ID
        let (chain_tail, recovery_id) = match v {
            27 | 28 => (vec![], v - 27),
            35.. => (
                vec![rlp::uint((v - 35) / 2), rlp::uint(0), rlp::uint(0)],
                (v - 35) % 2,
            ),
            _ => return Err(TxError::InvalidTransaction),
        };
        // 用前 6 个字段（+ 链 ID 尾巴）重建签名时的数据
        let unsigned = [fields[..6].to_vec(), chain_tail].concat();
        let hash = Keccak256::digest(rlp::encode(&Item::List(unsigned))).into();
        (hash, rs_of(&fields[7], &fields[8])?, recovery_id as u8)
    } else if first == TYPE_EIP1559 {
        let fields = expect_list(rlp::decode(&raw[1..])?, 12)?;
        let parity = rlp::to_uint(&fields[9])?;
        // 签名数据是前 9 个字段（不含 yParity、r、s），同样带上类型字节
        let payload = rlp::encode(&Item::List(fields[..9].to_vec()));
        let hash = Keccak256::digest([&[TYPE_EIP1559][..], &payload].concat()).into();
        let parity = u8::try_from(parity).map_err(|_| TxError::InvalidSignature)?;
        (hash, rs_of(&fields[10], &fields[11])?, parity)
    } else {
        return Err(TxError::InvalidTransaction);
    };
    recover_from_hash(&hash, &rs, recovery_id)
}

/// 检查条目是恰好有 `n` 个元素的列表，并取出元素。
fn expect_list(item: Item, n: usize) -> Result<Vec<Item>, TxError> {
    match item {
        Item::List(fields) if fields.len() == n => Ok(fields),
        _ => Err(TxError::InvalidTransaction),
    }
}

/// 把 RLP 中按整数存放的 r、s 还原成 64 字节 r‖s（左侧补零到各 32 字节）。
fn rs_of(r: &Item, s: &Item) -> Result<[u8; 64], TxError> {
    let mut out = [0u8; 64];
    for (i, item) in [r, s].into_iter().enumerate() {
        let Item::Bytes(bytes) = item else {
            return Err(TxError::InvalidTransaction);
        };
        if bytes.len() > 32 {
            return Err(TxError::InvalidSignature);
        }
        out[i * 32 + 32 - bytes.len()..(i + 1) * 32].copy_from_slice(bytes);
    }
    Ok(out)
}

/// 测试：对应 OpenSpec 规格 `eth-transaction` 中的交易场景。
#[cfg(test)]
mod tests {
    use super::*;

    /// Hardhat / Anvil 公开测试账户 #0 的私钥（全世界公开，切勿存入真实资产）。
    const HARDHAT_0_KEY: &str = "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";

    /// Hardhat 公开测试账户 #1 的地址，作为转账接收方。
    const HARDHAT_1_ADDRESS: &str = "70997970C51812dc3A010C7d01b50e0d17dc79C8";

    /// 测试辅助：十六进制 → 定长字节数组。
    fn arr<const N: usize>(s: &str) -> [u8; N] {
        hex::decode(s.trim_start_matches("0x"))
            .unwrap()
            .try_into()
            .unwrap()
    }

    /// EIP-155 规范中的示例交易（nonce 9、20 Gwei、1 ETH 转给 0x3535…35、chainId 1）。
    fn eip155_example() -> LegacyTx {
        LegacyTx {
            nonce: 9,
            gas_price: 20_000_000_000,
            gas_limit: 21000,
            to: Some([0x35; 20]),
            value: 1_000_000_000_000_000_000,
            data: vec![],
            chain_id: 1,
        }
    }

    /// 规则：签名交易时无效私钥返回错误而不是 panic。
    /// 数据：32 字节全 0 的私钥。
    #[test]
    fn rejects_zero_private_key() {
        assert_eq!(
            eip155_example().sign(&[0; 32]),
            Err(TxError::InvalidPrivateKey)
        );
    }

    /// 规则：EIP-155 传统交易的签名、序列化与交易哈希。
    /// 数据：EIP-155 规范原文示例（私钥为 32 个 0x46），并用 Python eth-account 0.14.0 复核。
    #[test]
    fn eip155_spec_example() {
        let raw = eip155_example().sign(&[0x46; 32]).unwrap();
        assert_eq!(hex::encode(&raw), "f86c098504a817c800825208943535353535353535353535353535353535353535880de0b6b3a76400008025a028ef61340bd939bc2195fe537567866003e1a15d3c71ff63e1590620aa636276a067cbe9d8997f761aecb703304b3800ccf555c9f3dc64214b297fb1966a3b6d83");
        assert_eq!(
            hex::encode(tx_hash(&raw)),
            "33469b22e9f636356c4160a87eb19df52b7412e8eac32a4a55ffe88ea8350788"
        );
    }

    /// 规则：本地链（chainId 31337）上的传统交易，v = 31337 × 2 + 35 + 恢复 ID。
    /// 数据：Python eth-account 0.14.0 用 Hardhat 账户 #0 签名 12345 wei 转给账户 #1。
    #[test]
    fn legacy_tx_on_local_chain() {
        let tx = LegacyTx {
            nonce: 1,
            gas_price: 1_000_000_000,
            gas_limit: 21000,
            to: Some(arr(HARDHAT_1_ADDRESS)),
            value: 12345,
            data: vec![],
            chain_id: 31337,
        };
        let raw = tx.sign(&arr(HARDHAT_0_KEY)).unwrap();
        assert_eq!(hex::encode(&raw), "f86701843b9aca008252089470997970c51812dc3a010c7d01b50e0d17dc79c88230398082f4f5a0b89dcdee4ee21af0b4792bb5d84e4a6346ab0037ab8c0f5e5dcc22c4e8a44ae0a021f233dcaa55cbc9146711b3d6690b607dd2ab4646bfb747432569fa8ad670ba");
        assert_eq!(
            hex::encode(tx_hash(&raw)),
            "54924c2f9e74487d9bb37c00d366bda7478259a9cff187d6269edc94dd845543"
        );
    }

    /// 测试辅助：Hardhat 账户 #0 在本地链上给账户 #1 转 1 ETH 的 EIP-1559 交易。
    fn local_1559_transfer() -> Eip1559Tx {
        Eip1559Tx {
            chain_id: 31337,
            nonce: 0,
            max_priority_fee_per_gas: 1_000_000_000,
            max_fee_per_gas: 2_000_000_000,
            gas_limit: 21000,
            to: Some(arr(HARDHAT_1_ADDRESS)),
            value: 1_000_000_000_000_000_000,
            data: vec![],
        }
    }

    /// 规则：EIP-1559 交易以类型字节 0x02 开头，签名与序列化与独立实现一致，交易哈希包含类型字节。
    /// 数据：Python eth-account 0.14.0 用 Hardhat 账户 #0 签名（chainId 31337，1 ETH 转给账户 #1）。
    #[test]
    fn eip1559_local_transfer() {
        let raw = local_1559_transfer().sign(&arr(HARDHAT_0_KEY)).unwrap();
        assert_eq!(hex::encode(&raw), "02f874827a6980843b9aca0084773594008252089470997970c51812dc3a010c7d01b50e0d17dc79c8880de0b6b3a764000080c080a074128fd7d42631897474d93692787a2e56b813754468caaca4993c641c986a37a06d5a3b027177cc2841199b70400fece0a29ac5eabee2fa9cbf9b6aa213716c48");
        assert_eq!(
            hex::encode(tx_hash(&raw)),
            "7d4c13ed95c0cee830d7457ec5a5976db1fc301cfa7a23fef0039a7ccf6aea87"
        );
    }

    /// 规则：带调用数据的 EIP-1559 交易（调用 USDT 合约的 transfer），value 为 0。
    /// 数据：Python eth-account 0.14.0 用 Hardhat 账户 #0 签名；data 为 transfer(账户 #1, 100000000)。
    #[test]
    fn eip1559_with_calldata() {
        let tx = Eip1559Tx {
            chain_id: 1,
            nonce: 7,
            max_priority_fee_per_gas: 2_000_000_000,
            max_fee_per_gas: 30_000_000_000,
            gas_limit: 60000,
            to: Some(arr("dAC17F958D2ee523a2206206994597C13D831ec7")),
            value: 0,
            data: hex::decode("a9059cbb00000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c80000000000000000000000000000000000000000000000000000000005f5e100").unwrap(),
        };
        let raw = tx.sign(&arr(HARDHAT_0_KEY)).unwrap();
        assert_eq!(
            hex::encode(tx_hash(&raw)),
            "186640d99c61d6c438b4562fd9ce754ad255aef4fff169a8b29fe7c16a54cec0"
        );
    }

    /// 规则：从原始交易恢复发送者——节点就是这样知道"这笔钱从谁的账户扣"的（交易里没有 from 字段）。
    /// 数据：EIP-155 规范示例（发送者由 eth-account 0.14.0 算出）与 Hardhat 账户 #0 的 EIP-1559 交易。
    #[test]
    fn recovers_sender_of_both_types() {
        let legacy = eip155_example().sign(&[0x46; 32]).unwrap();
        let sender = recover_sender(&legacy).unwrap();
        assert_eq!(
            ex01_eth_address::to_checksum(&sender),
            "0x9d8A62f656a8d1615C1294fd71e9CFb3E4855A4F"
        );

        let typed = local_1559_transfer().sign(&arr(HARDHAT_0_KEY)).unwrap();
        let sender = recover_sender(&typed).unwrap();
        assert_eq!(
            ex01_eth_address::to_checksum(&sender),
            "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"
        );
    }

    /// 规则：截断的交易与不支持的交易类型返回错误而不是 panic。
    /// 数据：EIP-1559 交易去掉最后 1 字节；把类型字节改为 0x05。
    #[test]
    fn rejects_malformed_raw_transactions() {
        let mut raw = local_1559_transfer().sign(&arr(HARDHAT_0_KEY)).unwrap();
        let truncated = &raw[..raw.len() - 1];
        assert!(matches!(recover_sender(truncated), Err(TxError::Rlp(_))));
        raw[0] = 0x05;
        assert_eq!(recover_sender(&raw), Err(TxError::InvalidTransaction));
    }

    /// 规则：交易签名必须是低 s（EIP-2），高 s 的"延展交易"被拒绝。
    /// 数据：解码 Hardhat 账户 #0 的 EIP-1559 交易，把 s 换成 n − s 并翻转 yParity 后重新编码。
    #[test]
    fn rejects_high_s_transaction() {
        let raw = local_1559_transfer().sign(&arr(HARDHAT_0_KEY)).unwrap();
        let rlp::Item::List(mut fields) = rlp::decode(&raw[1..]).unwrap() else {
            panic!("应为列表")
        };
        let rlp::Item::Bytes(s_bytes) = &fields[11] else {
            panic!("s 应为字节串")
        };
        let mut s32 = [0u8; 32];
        s32[32 - s_bytes.len()..].copy_from_slice(s_bytes);
        fields[11] = scalar_item(&n_minus(&s32));
        let parity = rlp::to_uint(&fields[9]).unwrap();
        fields[9] = rlp::uint(1 - parity);
        let tampered = [vec![0x02], rlp::encode(&rlp::Item::List(fields))].concat();
        assert_eq!(recover_sender(&tampered), Err(TxError::InvalidSignature));
    }

    /// 测试辅助：计算 n − x（secp256k1 曲线阶减去 32 字节大端序整数，逐字节借位）。
    fn n_minus(x: &[u8; 32]) -> [u8; 32] {
        let n: [u8; 32] = arr("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
        let mut out = [0u8; 32];
        let mut borrow = 0i16;
        for i in (0..32).rev() {
            let d = n[i] as i16 - x[i] as i16 - borrow;
            borrow = (d < 0) as i16;
            out[i] = (d + 256 * borrow) as u8;
        }
        out
    }
}
