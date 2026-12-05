//! # 练习 2：消息签名与恢复签名者
//!
//! 学什么：以太坊钱包"签名一段消息"（`personal_sign`，EIP-191）的完整规则，
//! 以及服务器如何仅凭"消息 + 签名"算出是哪个地址签的——这是"用钱包登录"的原理。
//!
//! ```text
//! 签名：消息 → 加 EIP-191 前缀 → Keccak-256 → ECDSA 签名 → r‖s‖v（65 字节）
//! 恢复：消息 + 签名 → 公钥 → 地址（复用练习 1）→ 与声称的地址比对
//! ```
//!
//! ECDSA 的椭圆曲线数学用 `k256`，以太坊特有的规则（前缀、v 的换算、签名编解码与校验）全部手写。
//!
//! 演示：`cargo run -p ex02-eth-signature --example demo`
//! 测试：`cargo test -p ex02-eth-signature`
//! 笔记：本文件夹的 `README.md`

use k256::ecdsa::{RecoveryId, Signature, SigningKey, VerifyingKey};
use sha3::{Digest, Keccak256};
use std::fmt;

/// 签名、恢复过程中可能出现的错误。每个变体对应签名校验中的一个关卡。
#[derive(Debug, PartialEq, Eq)]
pub enum SignatureError {
    /// 私钥不在 secp256k1 曲线阶范围 [1, n-1] 内。
    InvalidPrivateKey,
    /// 签名不是 65 字节（r 32 + s 32 + v 1）。
    InvalidLength,
    /// v 不是 27、28（以太坊标准）或 0、1（部分硬件钱包的写法）。
    InvalidV,
    /// r 或 s 为 0，或大于等于曲线阶 n，不是合法的 ECDSA 签名。
    InvalidSignature,
    /// s 位于曲线阶的高半区（s > n/2），属于可被延展的签名，按 EIP-2 规则拒绝。
    HighS,
    /// 数学上无法从这个签名恢复出公钥。
    RecoveryFailed,
}

impl fmt::Display for SignatureError {
    /// 输出给人看的中文错误信息。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            SignatureError::InvalidPrivateKey => "无效私钥：必须在 [1, n-1] 范围内",
            SignatureError::InvalidLength => "签名长度错误：必须是 65 字节",
            SignatureError::InvalidV => "v 非法：必须是 27、28（或 0、1）",
            SignatureError::InvalidSignature => "签名非法：r、s 必须在 [1, n-1] 范围内",
            SignatureError::HighS => "高 s 值：s 必须不大于 n/2（防止签名延展）",
            SignatureError::RecoveryFailed => "无法从签名恢复公钥",
        };
        write!(f, "{text}")
    }
}

// 实现标准错误 trait，便于和 `?`、`Box<dyn Error>` 等错误处理方式配合使用
impl std::error::Error for SignatureError {}

/// 计算 EIP-191 个人消息哈希（钱包 `personal_sign` 签名前做的那一步）。
///
/// - 输入：消息的原始字节（文字消息请传 `"...".as_bytes()`，即 UTF-8 字节）
/// - 输出：32 字节 Keccak-256 哈希
pub fn hash_message(message: &[u8]) -> [u8; 32] {
    // 前缀以 0x19 开头：传统交易是一个 RLP 列表（首字节 ≥ 0xc0），以 0x19 开头的数据
    // 不可能是一个完整的 RLP 结构，因此签名的消息不会被当成交易——签消息不会被骗成签转账
    let mut hasher = Keccak256::new();
    hasher.update(
        b"Ethereum Signed Message:
",
    );
    // 长度是消息的字节数（十进制文本），中文等多字节字符要按 UTF-8 字节计
    hasher.update(message.len().to_string().as_bytes());
    hasher.update(message);
    hasher.finalize().into()
}

/// 用私钥对消息做以太坊个人消息签名（等同钱包的 `personal_sign`）。
///
/// - 输入：32 字节私钥、消息原始字节
/// - 输出：65 字节签名 r(32)‖s(32)‖v(1)，v 为 27 或 28
/// - 错误：私钥无效时返回 [`SignatureError::InvalidPrivateKey`]
pub fn sign_message(private_key: &[u8; 32], message: &[u8]) -> Result<[u8; 65], SignatureError> {
    // 构造签名密钥时 k256 会校验私钥范围 [1, n-1]
    let signing_key =
        SigningKey::from_slice(private_key).map_err(|_| SignatureError::InvalidPrivateKey)?;
    let hash = hash_message(message);
    // 用 prehash 接口：以太坊已经自己算好了哈希（EIP-191 + Keccak-256），
    // 若用普通 sign 接口，库会再用 SHA-256 哈希一次，结果就和所有钱包都不一样了。
    // k256 内部按 RFC 6979 由私钥和哈希确定性地生成随机数 k，并把 s 规范到低半区
    let (signature, recovery_id) = signing_key.sign_prehash_recoverable(&hash);

    let mut out = [0u8; 65];
    // 前 64 字节：r(32) ‖ s(32)，均为大端序
    out[..64].copy_from_slice(&signature.to_bytes());
    // 最后 1 字节 v = 恢复 ID(0 或 1) + 27。恢复 ID 告诉验证方"公钥对应两个候选点中的哪一个"；
    // 加 27 是沿用比特币早期签名格式的历史约定
    out[64] = recovery_id.to_byte() + 27;
    Ok(out)
}

/// 由消息和签名恢复出签名者的 20 字节地址。
///
/// - 输入：消息原始字节、签名（应为 65 字节 r‖s‖v）
/// - 输出：签名者地址（可用 `ex01_eth_address::to_checksum` 格式化）
/// - 错误：签名格式非法时返回对应的 [`SignatureError`]
pub fn recover_address(message: &[u8], signature: &[u8]) -> Result<[u8; 20], SignatureError> {
    // 校验由外到内，每一关对应一个错误类型。签名来自外部，可能是任意字节，绝不能 panic

    // 关卡 1：长度。先检查长度，后面按下标取 r、s、v 才不会越界
    if signature.len() != 65 {
        return Err(SignatureError::InvalidLength);
    }

    // 关卡 2：v。以太坊写 27/28，部分硬件钱包写 0/1，统一换算成恢复 ID 0/1；
    // 恢复 ID 2/3 表示签名点 R 的 x 坐标 ≥ n（概率约 2⁻¹²⁷），以太坊的 v 不表示这种情况，一律拒绝
    let recovery_id = match signature[64] {
        27 | 28 => signature[64] - 27,
        0 | 1 => signature[64],
        _ => return Err(SignatureError::InvalidV),
    };
    let recovery_id = RecoveryId::from_byte(recovery_id).expect("0 或 1 一定是合法的恢复 ID");

    // 关卡 3：r、s 的范围。from_slice 会拒绝 r 或 s 为 0、大于等于曲线阶 n 的值
    let signature =
        Signature::from_slice(&signature[..64]).map_err(|_| SignatureError::InvalidSignature)?;

    // 关卡 4：低 s 规则（EIP-2）。对任何有效签名 (r, s)，(r, n - s) 配合翻转的 v 也能恢复出
    // 同一地址——同一条消息就有了两个"有效"签名（签名延展性）。如果系统用签名去重
    // （例如"这个签名用过了"），攻击者改一下 s 就能绕过。所以只接受 s ≤ n/2 的那一个。
    // normalize_s 会把高 s 换成 n - s；结果和原值不同，说明原来的 s 在高半区
    if signature.normalize_s() != signature {
        return Err(SignatureError::HighS);
    }

    // 哈希必须由我们自己从消息算出：若直接接受外部传入的"哈希"，
    // 攻击者可以构造出让恢复结果变成任意公钥的输入
    let hash = hash_message(message);
    // 关卡 5：恢复公钥。极少数情况下数学上恢复不出有效的点
    let verifying_key = VerifyingKey::recover_from_prehash(&hash, &signature, recovery_id)
        .map_err(|_| SignatureError::RecoveryFailed)?;

    // 恢复出的公钥转成 65 字节未压缩格式，交给练习 1 的函数推导地址
    let public_key: [u8; 65] = verifying_key
        .to_sec1_point(false)
        .as_bytes()
        .try_into()
        .expect("未压缩公钥固定 65 字节");
    Ok(ex01_eth_address::address_from_public(&public_key))
}

/// 验证签名是否由期望的地址签出。
///
/// - 输入：消息原始字节、签名、期望的 20 字节地址
/// - 输出：恢复出的地址等于期望地址时返回 `true`；签名非法或地址不符一律返回 `false`
pub fn verify_message(message: &[u8], signature: &[u8], expected: &[u8; 20]) -> bool {
    // 以太坊签名里不含公钥，验证的方式是"恢复出签名者，再看是不是期望的那个人"。
    // 任何错误（格式非法、恢复失败）都说明无法证明是期望地址签的，按不通过处理
    recover_address(message, signature).is_ok_and(|address| &address == expected)
}

/// 测试：每个测试对应 OpenSpec 规格 `eth-signature` 中的一个场景。
#[cfg(test)]
mod tests {
    use super::*;

    /// Hardhat / Anvil 公开测试账户 #0 的私钥（全世界公开，切勿存入真实资产）。
    const HARDHAT_0_KEY: &str = "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";

    /// 对照数据：(消息, 签名 r‖s‖v)，由 Python eth-account 0.14.0 用 Hardhat 账户 #0 签名得到
    /// （`Account.sign_message(encode_defunct(text=消息), 私钥).signature`）。
    /// 三条分别覆盖 v = 27、v = 28、多字节 UTF-8 消息。
    const VECTORS: [(&str, &str); 3] = [
        ("hello world", "a461f509887bd19e312c0c58467ce8ff8e300d3c1a90b608a760c5b80318eaf15fe57c96f9175d6cd4daad4663763baa7e78836e067d0163e9a2ccf2ff753f5b1b"),
        ("hello web3", "8be4467bc8e7dd3aea9a1b7547842c16e545b428eba9ea3f8f66083fab48ed777817da61b9fea629899f49871dbac8cc227ff93d9c7d04b033bd8b87829906ab1c"),
        ("你好，Web3", "81a22ac7c3b957452119a7ff92195090a617922b7205fa26293bd32a6d352e873b200eed2d18114af3d4cbd7e7a2f1d46aa4f41131765a0fd207fa1c09b437271b"),
    ];

    /// secp256k1 曲线阶 n 的一半（n/2，向下取整），用于判断 s 是否在低半区。
    /// 由 SEC 2 标准中的 n = FFFFFFFF FFFFFFFF FFFFFFFF FFFFFFFE BAAEDCE6 AF48A03B BFD25E8C D0364141 右移一位得到。
    const HALF_N: &str = "7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a0";

    /// Hardhat 账户 #0 的地址（练习 1 已验证由上面的私钥推出）。
    const HARDHAT_0_ADDRESS: &str = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";

    /// secp256k1 曲线阶 n（SEC 2 标准）。
    const N: &str = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141";

    /// 测试辅助：计算 n - x（32 字节大端序整数减法，从最低位开始逐字节借位）。
    fn n_minus(x: &[u8]) -> Vec<u8> {
        let n = unhex(N);
        let mut out = vec![0u8; 32];
        let mut borrow = 0i16;
        for i in (0..32).rev() {
            let mut d = n[i] as i16 - x[i] as i16 - borrow;
            borrow = if d < 0 { 1 } else { 0 };
            if d < 0 {
                d += 256;
            }
            out[i] = d as u8;
        }
        out
    }

    /// 测试辅助：把 `0x` 开头的地址字符串解析为 20 字节。
    fn address(s: &str) -> [u8; 20] {
        unhex(s).try_into().unwrap()
    }

    /// 测试辅助：Hardhat 账户 #0 的私钥字节。
    fn hardhat_key() -> [u8; 32] {
        unhex(HARDHAT_0_KEY).try_into().unwrap()
    }

    /// 测试辅助：把十六进制字符串解析为字节，格式不对直接 panic。
    fn unhex(s: &str) -> Vec<u8> {
        hex::decode(s.trim_start_matches("0x")).unwrap()
    }

    /// 规则：EIP-191 哈希 = Keccak256("\x19Ethereum Signed Message:\n" + 字节长度 + 消息)。
    /// 数据：Python eth-account 0.14.0 的 `_hash_eip191_message(encode_defunct(text="hello world"))`。
    #[test]
    fn hash_of_english_message() {
        assert_eq!(
            hash_message(b"hello world").to_vec(),
            unhex("d9eba16ed0ecae432b71fe008c98cc872bb4cc214d3220a36f365326cf807d68")
        );
    }

    /// 规则：前缀中的长度按 UTF-8 字节数计算，而不是字符数（7 个字符、13 个字节，前缀写 13）。
    /// 数据：Python eth-account 0.14.0，消息 `你好，Web3`。
    #[test]
    fn hash_of_chinese_message_uses_byte_length() {
        assert_eq!(
            hash_message("你好，Web3".as_bytes()).to_vec(),
            unhex("5dce622a2b7df3b5fb6dde6a96213443a8c23c858636f2406ef2749a31cff6ce")
        );
    }

    /// 规则：无效私钥签名时返回错误而不是 panic。
    /// 数据：32 字节全 0（0 不在 [1, n-1] 范围内）。
    #[test]
    fn sign_rejects_zero_private_key() {
        assert_eq!(
            sign_message(&[0u8; 32], b"hello world"),
            Err(SignatureError::InvalidPrivateKey)
        );
    }

    /// 规则：确定性签名（RFC 6979）与独立实现逐字节一致，覆盖 v = 27、v = 28 和中文消息。
    /// 数据：上方 VECTORS（eth-account 0.14.0 生成）。
    #[test]
    fn signatures_match_eth_account() {
        for (message, expected) in VECTORS {
            let signature = sign_message(&hardhat_key(), message.as_bytes()).unwrap();
            assert_eq!(hex::encode(signature), expected, "消息：{message}");
        }
    }

    /// 规则：签名的 s 必须在低半区（s ≤ n/2，EIP-2）。
    /// 数据：对 VECTORS 中三条消息重新签名，取第 32..64 字节（s）与 n/2 比较；
    /// 两个等长的大端序字节数组按字典序比较，结果与数值大小比较一致。
    #[test]
    fn signatures_use_low_s() {
        let half_n = unhex(HALF_N);
        for (message, _) in VECTORS {
            let signature = sign_message(&hardhat_key(), message.as_bytes()).unwrap();
            assert!(signature[32..64] <= half_n[..], "消息：{message}");
        }
    }

    /// 规则：由消息和签名恢复出签名者地址。
    /// 数据：VECTORS 的三组签名（eth-account 用 Hardhat 账户 #0 签出），都应恢复出该账户地址。
    #[test]
    fn recovers_signer_address() {
        for (message, signature) in VECTORS {
            let address = recover_address(message.as_bytes(), &unhex(signature)).unwrap();
            assert_eq!(
                ex01_eth_address::to_checksum(&address),
                HARDHAT_0_ADDRESS,
                "消息：{message}"
            );
        }
    }

    /// 规则：v 为 0/1（部分硬件钱包的写法）时视同 27/28。
    /// 数据：`hello world` 的签名（v = 27），把最后一个字节改为 0。
    #[test]
    fn recovers_with_v_as_0_or_1() {
        let mut signature = unhex(VECTORS[0].1);
        signature[64] = 0;
        let address = recover_address(b"hello world", &signature).unwrap();
        assert_eq!(ex01_eth_address::to_checksum(&address), HARDHAT_0_ADDRESS);
    }

    /// 规则：签名长度不是 65 字节时返回 InvalidLength，而不是越界 panic。
    /// 数据：`hello world` 的有效签名去掉最后 1 字节（64 字节）、末尾多加 1 字节（66 字节）。
    #[test]
    fn rejects_wrong_length() {
        let signature = unhex(VECTORS[0].1);
        assert_eq!(
            recover_address(b"hello world", &signature[..64]),
            Err(SignatureError::InvalidLength)
        );
        let mut longer = signature.clone();
        longer.push(0);
        assert_eq!(
            recover_address(b"hello world", &longer),
            Err(SignatureError::InvalidLength)
        );
    }

    /// 规则：v 只能是 0、1、27、28，其他值返回 InvalidV。
    /// 数据：`hello world` 的有效签名，把 v 从 27 改为 29。
    #[test]
    fn rejects_invalid_v() {
        let mut signature = unhex(VECTORS[0].1);
        signature[64] = 29;
        assert_eq!(
            recover_address(b"hello world", &signature),
            Err(SignatureError::InvalidV)
        );
    }

    /// 规则：r 为 0 不是合法的 ECDSA 签名，返回 InvalidSignature。
    /// 数据：`hello world` 的有效签名，把 r（前 32 字节）全部改为 0。
    #[test]
    fn rejects_zero_r() {
        let mut signature = unhex(VECTORS[0].1);
        signature[..32].fill(0);
        assert_eq!(
            recover_address(b"hello world", &signature),
            Err(SignatureError::InvalidSignature)
        );
    }

    /// 规则：高 s 值签名必须被拒绝（EIP-2，防止签名延展）。
    /// 数据：`hello world` 的有效签名，s 替换为 n - s 并把 v 在 27/28 间翻转——
    /// 这样构造出的"延展签名"在数学上仍能恢复出同一个地址，正因如此必须显式拒绝。
    #[test]
    fn rejects_high_s() {
        let mut signature = unhex(VECTORS[0].1);
        let high_s = n_minus(&signature[32..64]);
        signature[32..64].copy_from_slice(&high_s);
        signature[64] = if signature[64] == 27 { 28 } else { 27 };
        assert_eq!(
            recover_address(b"hello world", &signature),
            Err(SignatureError::HighS)
        );
    }

    /// 规则：消息、签名、地址三者匹配时验证通过。
    /// 数据：`hello world` 及其签名（VECTORS[0]）、Hardhat 账户 #0 地址。
    #[test]
    fn verify_accepts_valid_signature() {
        assert!(verify_message(
            b"hello world",
            &unhex(VECTORS[0].1),
            &address(HARDHAT_0_ADDRESS)
        ));
    }

    /// 规则：消息被篡改后验证不通过（恢复出的是另一个地址）。
    /// 数据：用 `hello world` 的签名验证 `hello World`（只改了一个字母的大小写）。
    #[test]
    fn verify_rejects_tampered_message() {
        assert!(!verify_message(
            b"hello World",
            &unhex(VECTORS[0].1),
            &address(HARDHAT_0_ADDRESS)
        ));
    }

    /// 规则：期望地址与签名者不符时验证不通过。
    /// 数据：`hello world` 及其签名，期望地址换成练习 1 中以太坊文档示例账户的地址。
    #[test]
    fn verify_rejects_wrong_address() {
        let other = address("0x2c7536E3605D9C16a7a3D7b1898e529396a65c23");
        assert!(!verify_message(
            b"hello world",
            &unhex(VECTORS[0].1),
            &other
        ));
    }

    /// 规则：签名被篡改后验证不通过（无论恢复出别的地址还是恢复失败，都不能 panic）。
    /// 数据：`hello world` 的签名，把 r 的第一个字节取反。
    #[test]
    fn verify_rejects_tampered_signature() {
        let mut signature = unhex(VECTORS[0].1);
        signature[0] ^= 0xff;
        assert!(!verify_message(
            b"hello world",
            &signature,
            &address(HARDHAT_0_ADDRESS)
        ));
    }
}
