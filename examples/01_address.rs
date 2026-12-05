//! 练习 1 演示：逐步展示 私钥 → 公钥 → Keccak-256 → 地址 → EIP-55
//! 运行：cargo run --example 01_address
use sha3::{Digest, Keccak256};
use web3_learning::eth::address::*;

fn show(private_key: &[u8; 32]) {
    let public_key = public_key_from_private(private_key).expect("私钥有效");
    let hash = Keccak256::digest(&public_key[1..]);
    let address = address_from_public(&public_key);

    println!("1. 私钥（32 字节）       0x{}", hex::encode(private_key));
    println!("2. 公钥（65 字节）       0x{}", hex::encode(public_key));
    println!("   = 0x04 前缀 + X 坐标 + Y 坐标，计算地址时去掉 0x04");
    println!("3. Keccak-256(X||Y)      0x{}", hex::encode(hash));
    println!("4. 取后 20 字节          0x{}", hex::encode(address));
    println!("5. EIP-55 校验和地址     {}", to_checksum(&address));
}

fn main() {
    println!("== 公开测试账户：Hardhat / Anvil 账户 #0 ==");
    let hardhat_0 = hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
        .unwrap()
        .try_into()
        .unwrap();
    show(&hardhat_0);

    println!("\n== 随机生成的新钱包 ==");
    println!("⚠ 仅供学习、切勿存入真实资产：私钥已打印在终端里，不再安全");
    show(&generate_private_key());
}
