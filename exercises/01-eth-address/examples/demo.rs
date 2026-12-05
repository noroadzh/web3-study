//! # 练习 1 演示：逐步展示地址推导过程
//!
//! 学什么：亲眼看到 私钥 → 公钥 → Keccak-256 → 取后 20 字节 → EIP-55 每一步的中间结果，
//! 特别是"地址正好是哈希的后 40 个十六进制字符"。
//!
//! 运行：`cargo run -p ex01-eth-address --example demo`
//!
//! 先用公开测试账户演示（结果固定，可与 Hardhat/Anvil 对照），再随机生成一个新钱包。

use ex01_eth_address::*;
use sha3::{Digest, Keccak256};

/// 打印某个私钥推导地址的全部中间结果。
///
/// - 输入：32 字节私钥
/// - 若私钥无效会 panic（本演示只传入公开测试私钥和随机生成的有效私钥）
fn show(private_key: &[u8; 32]) {
    let public_key = public_key_from_private(private_key).expect("私钥有效");
    // 这里单独再算一次哈希，只为把中间值打印出来；库里的 address_from_public 做的是同样的事
    let hash = Keccak256::digest(&public_key[1..]);
    let address = address_from_public(&public_key);

    println!("1. 私钥（32 字节）       0x{}", hex::encode(private_key));
    println!("2. 公钥（65 字节）       0x{}", hex::encode(public_key));
    println!("   = 0x04 前缀 + X 坐标 + Y 坐标，计算地址时去掉 0x04");
    println!("3. Keccak-256(X||Y)      0x{}", hex::encode(hash));
    println!("4. 取后 20 字节          0x{}", hex::encode(address));
    println!("5. EIP-55 校验和地址     {}", to_checksum(&address));
}

/// 演示入口：先展示公开测试账户，再展示随机生成的钱包。
fn main() {
    println!("== 公开测试账户：Hardhat / Anvil 账户 #0 ==");
    // 公开测试私钥：全世界都知道，只能用于学习和本地开发链
    let hardhat_0 = hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
        .unwrap()
        .try_into()
        .unwrap();
    show(&hardhat_0);

    println!("\n== 随机生成的新钱包 ==");
    // 私钥一旦打印到终端就可能被他人看到（终端历史、录屏等），所以必须给出警告
    println!("⚠ 仅供学习、切勿存入真实资产：私钥已打印在终端里，不再安全");
    show(&generate_private_key());
}
