# Rust Web3 学习

## 环境准备

> Ubuntu 26.04 完整搭建步骤见 [docs/ubuntu-26.04-rust-setup.md](docs/ubuntu-26.04-rust-setup.md)

```bash
# 安装 Rust（Windows 下载 rustup-init.exe：https://rustup.rs）
rustup default stable
cargo run     # 运行迷你区块链示例
cargo test    # 运行测试
```

## 学习路线

| 阶段 | 内容 | 练习 |
|------|------|------|
| 1. 密码学基础 | 哈希（SHA-256 / Keccak-256）、非对称加密、secp256k1 签名、Merkle 树 | `src/main.rs` 迷你链；自己实现 Merkle 根 |
| 2. 区块链原理 | 区块结构、PoW / PoS、UTXO 与账户模型、交易与 nonce | 给迷你链加交易和余额校验 |
| 3. 以太坊 / EVM | 账户、Gas、ABI、事件日志、JSON-RPC | 用 [alloy](https://github.com/alloy-rs/alloy) 查询余额、发送测试网交易 |
| 4. 智能合约 | Solidity 基础，[Foundry](https://book.getfoundry.sh) 编写与测试合约 | ERC-20 代币部署到 Sepolia |
| 5. Rust 链上开发 | [Solana](https://solana.com/docs) + [Anchor](https://www.anchor-lang.com)，或 [Substrate / Polkadot SDK](https://docs.polkadot.com) | 写一个计数器 Program |
| 6. 安全 | 重入、整数溢出、权限校验、预言机操纵 | 刷 [Ethernaut](https://ethernaut.openzeppelin.com) |

## 参考资料

- 《精通以太坊》Mastering Ethereum：https://github.com/ethereumbook/ethereumbook
- 以太坊官方文档：https://ethereum.org/zh/developers/docs/
- Rust 程序设计语言（中文）：https://kaisery.github.io/trpl-zh-cn/
