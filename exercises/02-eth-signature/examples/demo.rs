//! # 练习 2 演示：模拟一次"用钱包登录"
//!
//! 学什么：服务器不需要密码，只靠"消息 + 签名"就能确认用户是某个地址的主人。
//!
//! ```text
//! 服务器：生成带随机 nonce 的登录消息 ──▶ 钱包：用私钥签名 ──▶ 服务器：从签名恢复地址并比对
//! ```
//!
//! 运行：`cargo run -p ex02-eth-signature --example demo`
//!
//! 钱包使用 Hardhat 公开测试账户 #0；本演示不打印任何私钥。

use ex01_eth_address::{generate_private_key, to_checksum};
use ex02_eth_signature::{recover_address, sign_message, verify_message};

/// Hardhat / Anvil 公开测试账户 #0 的地址（用户声称自己是这个地址）。
const USER_ADDRESS: &str = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";

/// 服务器端：生成一条一次性的登录消息。
///
/// - 输入：用户声称的地址
/// - 输出：包含地址和随机 nonce 的登录消息文本
fn server_create_login_message(address: &str) -> String {
    // 借用练习 1 的私钥生成函数作为"操作系统安全随机数"来源，取前 8 字节当 nonce。
    // nonce 让每次登录的消息都不同：旧签名不能被拿来重放登录。
    // 真实服务还需要：服务器记住发出的 nonce、用过即作废、设置过期时间
    let nonce = hex::encode(&generate_private_key()[..8]);
    format!("欢迎登录 Web3 商城\n地址：{address}\nNonce：{nonce}")
}

/// 钱包端：用户点击"签名"后，钱包用私钥对消息签名。
///
/// - 输入：要签名的消息
/// - 输出：65 字节签名 r‖s‖v
fn wallet_sign(message: &str) -> [u8; 65] {
    // 私钥只存在于钱包里，永远不发给服务器；这里用的是公开测试私钥，且不打印
    let private_key: [u8; 32] =
        hex::decode("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80")
            .unwrap()
            .try_into()
            .unwrap();
    sign_message(&private_key, message.as_bytes()).expect("公开测试私钥有效")
}

/// 演示入口：一次正常登录 + 一次被篡改的登录。
fn main() {
    let claimed: [u8; 20] = hex::decode(&USER_ADDRESS[2..]).unwrap().try_into().unwrap();

    println!("== 1. 服务器生成登录消息 ==");
    let message = server_create_login_message(USER_ADDRESS);
    println!("{message}\n");

    println!("== 2. 钱包签名 ==");
    let signature = wallet_sign(&message);
    println!("r = 0x{}", hex::encode(&signature[..32]));
    println!("s = 0x{}", hex::encode(&signature[32..64]));
    println!("v = {}\n", signature[64]);

    println!("== 3. 服务器验证 ==");
    // 服务器只收到"消息 + 签名 + 声称的地址"，从签名里算出真正的签名者
    let recovered = recover_address(message.as_bytes(), &signature).expect("签名格式正确");
    println!("从签名恢复出的地址：{}", to_checksum(&recovered));
    println!("用户声称的地址：    {USER_ADDRESS}");
    let ok = verify_message(message.as_bytes(), &signature, &claimed);
    println!(
        "结果：{}\n",
        if ok {
            "✅ 登录成功"
        } else {
            "❌ 登录失败"
        }
    );

    println!("== 4. 攻击者篡改消息（把 Nonce 换掉，企图重放这个签名）==");
    // 消息里任何一个字节变了，哈希就完全不同，恢复出的地址也就不是原来的签名者
    let tampered = message.replace("Nonce：", "Nonce：0");
    let recovered = recover_address(tampered.as_bytes(), &signature).expect("签名格式正确");
    println!("从签名恢复出的地址：{}", to_checksum(&recovered));
    let ok = verify_message(tampered.as_bytes(), &signature, &claimed);
    println!(
        "结果：{}",
        if ok {
            "✅ 登录成功"
        } else {
            "❌ 登录失败（签名与消息不匹配）"
        }
    );
}
