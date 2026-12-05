//! # 练习 6 演示：商城下单时用 EIP-712 签名确认订单
//!
//! 学什么：用户在钱包里看到的是逐字段的订单信息（而不是一串十六进制），签名后服务器能精确验证每个字段；
//! 金额被篡改、订单被拿到别的链上使用，验证都会失败。
//!
//! 运行：`cargo run -p ex06-eth-eip712 --example demo`
//!
//! 买家使用 Hardhat 公开测试账户 #0；本演示不打印私钥。

use ex01_eth_address::to_checksum;
use ex06_eth_eip712::{digest, recover_digest, sign_digest, Domain, Order};

/// 十六进制 → 定长字节数组。
fn arr<const N: usize>(s: &str) -> [u8; N] {
    hex::decode(s).unwrap().try_into().unwrap()
}

/// 服务器端验证：恢复签名者并与订单中的买家比对。
fn server_verify(domain: &Domain, order: &Order, signature: &[u8; 65]) -> bool {
    let d = digest(&domain.separator(), &order.struct_hash());
    recover_digest(&d, signature).is_ok_and(|signer| signer == order.buyer)
}

/// 演示入口：签名一个订单，再演示篡改金额与换链两种攻击。
fn main() {
    let domain = Domain {
        name: "Web3 Shop".into(),
        version: "1".into(),
        chain_id: 31337,
        verifying_contract: arr("5FbDB2315678afecb367f032d93F642f64180aa3"),
    };
    let order = Order {
        order_id: 1001,
        buyer: arr("f39Fd6e51aad88F6F4ce6aB8827279cffFb92266"),
        token: arr("dAC17F958D2ee523a2206206994597C13D831ec7"),
        amount: 100_000_000,
        deadline: 1_767_225_600,
    };

    println!("== 1. 钱包弹窗里用户看到的内容（逐字段，而不是一串十六进制）==");
    println!(
        "应用 {} v{}，链 ID {}",
        domain.name, domain.version, domain.chain_id
    );
    println!("订单号   {}", order.order_id);
    println!("买家     {}", to_checksum(&order.buyer));
    println!("代币     {}（USDT）", to_checksum(&order.token));
    println!("金额     {}（= 100 USDT）", order.amount);
    println!(
        "截止时间 {}（Unix 秒，2026-01-01 00:00 UTC）\n",
        order.deadline
    );

    println!("== 2. 签名摘要与签名 ==");
    println!("域分隔符   0x{}", hex::encode(domain.separator()));
    println!("结构体哈希 0x{}", hex::encode(order.struct_hash()));
    let d = digest(&domain.separator(), &order.struct_hash());
    println!("签名摘要   0x{}", hex::encode(d));
    // 公开测试私钥，只用于学习，不打印
    let key = arr("ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80");
    let signature = sign_digest(&key, &d).expect("私钥有效");
    println!("签名       0x{}\n", hex::encode(signature));

    println!("== 3. 服务器验证 ==");
    let ok = server_verify(&domain, &order, &signature);
    println!(
        "原订单：{}",
        if ok {
            "✅ 签名有效"
        } else {
            "❌ 签名无效"
        }
    );

    // 攻击 1：中间人把金额从 100 USDT 改成 1 个最小单位
    let mut cheap = order.clone();
    cheap.amount = 1;
    let ok = server_verify(&domain, &cheap, &signature);
    println!(
        "金额被改成 1：{}",
        if ok {
            "✅ 签名有效"
        } else {
            "❌ 签名无效"
        }
    );

    // 攻击 2：把测试链上签的订单拿到主网（chainId 1）使用
    let mainnet = Domain {
        chain_id: 1,
        ..domain.clone()
    };
    let ok = server_verify(&mainnet, &order, &signature);
    println!(
        "拿到 chainId 1 使用：{}",
        if ok {
            "✅ 签名有效"
        } else {
            "❌ 签名无效"
        }
    );
}
