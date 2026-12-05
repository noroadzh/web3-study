//! # 练习 4 演示：逐 32 字节拆解合约调用数据与返回值
//!
//! 学什么：看懂一笔 ERC-20 转账交易的 data 字段，以及 `symbol()` 返回的字符串是怎么编码的。
//!
//! 运行：`cargo run -p ex04-eth-abi --example demo`

use ex04_eth_abi::{decode, decode_call, encode, encode_call, selector, ParamType, Token};

/// 把字节按 32 字节一行打印，并给每行加说明，便于对照 ABI 规则。
fn print_words(data: &[u8], notes: &[&str]) {
    for (i, chunk) in data.chunks(32).enumerate() {
        let note = notes.get(i).copied().unwrap_or("");
        println!("  [{:>3}] {}  {note}", i * 32, hex::encode(chunk));
    }
}

/// 演示入口：编码并拆解 transfer 调用，再编码并解码 symbol() 的返回值。
fn main() {
    let to: [u8; 20] = hex::decode("70997970C51812dc3A010C7d01b50e0d17dc79C8")
        .unwrap()
        .try_into()
        .unwrap();
    // USDT 有 6 位小数，100 USDT 在链上记作 100 × 10⁶ = 100000000
    let amount = 100_000_000u128;

    println!("== 1. transfer(to, 100 USDT) 的调用数据 ==");
    let signature = "transfer(address,uint256)";
    let call = encode_call(signature, &[Token::Address(to), Token::Uint(amount)]);
    println!(
        "选择器 = Keccak256(\"{signature}\") 前 4 字节 = {}",
        hex::encode(selector(signature))
    );
    println!("参数（每行 32 字节，方括号内是偏移）：");
    print_words(
        &call[4..],
        &["← to：左侧补 12 个零字节", "← 金额：大端序左侧补零"],
    );

    println!("\n== 2. 反过来解析：这笔交易转给谁、转多少 ==");
    let args =
        decode_call(signature, &[ParamType::Address, ParamType::Uint], &call).expect("数据合法");
    // Token 的默认调试输出会把地址打印成十进制字节数组，这里转成常见的十六进制形式
    if let [Token::Address(to), Token::Uint(amount)] = args.as_slice() {
        println!(
            "转给 0x{}，金额 {amount}（= {} USDT）",
            hex::encode(to),
            amount / 1_000_000
        );
    }

    println!("\n== 3. symbol() 的返回值：动态类型 string ==");
    // 合约返回 "USDT" 时，节点返回的就是这样一段 ABI 数据
    let returned = encode(&[Token::String("USDT".into())]);
    print_words(
        &returned,
        &[
            "← 头部：内容从偏移 0x20 开始",
            "← 尾部：长度 4 字节",
            "← 尾部：\"USDT\" 的 UTF-8，右侧补零到 32 字节",
        ],
    );
    let decoded = decode(&[ParamType::String], &returned).expect("数据合法");
    println!("解码结果：{decoded:?}");
}
