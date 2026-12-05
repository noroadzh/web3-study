//! # 练习 7 演示：读取一条链的状态
//!
//! 学什么：几个最常用的 JSON-RPC 查询——链 ID、最新区块、余额、nonce、Gas 价格。
//!
//! 运行（本地链）：先在另一个终端运行 `anvil`，再运行 `cargo run -p ex07-eth-rpc --example demo`
//! 运行（其他节点）：`RPC_URL=<节点地址> ADDRESS=<要查询的地址> cargo run -p ex07-eth-rpc --example demo`
//! （例如 X Layer 测试网的 RPC 地址请以 OKX 官方文档为准）

use ex07_eth_rpc::Client;

/// 把 wei 换算成带 18 位小数的 ETH 文本（整数运算，避免浮点误差）。
fn format_eth(wei: u128) -> String {
    let unit = 10u128.pow(18);
    format!("{}.{:018}", wei / unit, wei % unit)
}

/// 演示入口：读取 RPC_URL 指向的节点状态。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".into());
    // 默认查询 Hardhat/Anvil 公开测试账户 #0
    let address_text = std::env::var("ADDRESS")
        .unwrap_or_else(|_| "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266".into());
    let address: [u8; 20] = hex::decode(address_text.trim_start_matches("0x"))?
        .try_into()
        .map_err(|_| "ADDRESS 必须是 20 字节地址")?;

    let client = Client::new(&url);
    println!("节点      {url}");
    // 链 ID 决定交易签名绑定哪条链（练习 3 的 EIP-155 / EIP-1559）
    println!("链 ID     {}", client.chain_id()?);
    println!("最新区块  {}", client.block_number()?);
    println!("地址      {address_text}");
    println!(
        "余额      {} （原生币，如 ETH / OKB）",
        format_eth(client.get_balance(&address)?)
    );
    // nonce = 这个地址已经发出的交易数，下一笔交易必须用这个数（练习 8 会用到）
    println!(
        "nonce     {}",
        client.get_transaction_count(&address, "latest")?
    );
    let gas_price = client.gas_price()?;
    println!(
        "Gas 价格  {gas_price} wei = {} Gwei",
        gas_price as f64 / 1e9
    );
    Ok(())
}
