# Design

## Context

- 现有项目是单个二进制 crate：`src/main.rs`（迷你 PoW 链），依赖 `sha2`、`hex`。
- 动机见 proposal.md；需求与验收场景见 `specs/eth-address/spec.md`。
- 前置设计讨论记录在 `docs/superpowers/specs/2026-12-06-eth-address-design.md`（方案 B1：底层原语用库，以太坊规则自己写）。
- 虚拟机的 crates.io 配置为 ustc 镜像（`~/.cargo/config.toml`），依赖下载走镜像。

## Goals / Non-Goals

**Goals:**
- 以太坊特有的推导规则（去前缀、哈希、截取、EIP-55）全部手写，代码短到能逐行读懂
- 模块结构可被后续练习 2~5（签名、交易编码、ABI、事件日志）直接复用

**Non-Goals:**
- 不手写椭圆曲线运算与 Keccak 算法
- 不做通用钱包库的抽象（trait、多链适配、密钥存储等）

## Decisions

### D1. 同一 package 内并存 lib 与 bin
新增 `src/lib.rs`（`pub mod eth;`）、`src/eth/mod.rs`（`pub mod address;`），练习代码放 `src/eth/address.rs`；`src/main.rs` 不动。
- 备选：Cargo workspace、每个练习一个 crate —— 对 5 个小练习来说结构过重，放弃。
- 备选：全部塞进 `main.rs` —— 后续练习无法复用，放弃。

### D2. 原语库：`k256` 0.14（默认特性）+ `sha3` 0.12
- `k256::SecretKey` 从字节构造时会校验 [1, n-1] 范围，直接满足"私钥有效性校验"需求；默认特性含 `std`→`getrandom`，可安全生成随机私钥，无需再引入 `rand_core`。
- 未压缩公钥通过 `ToSec1Point::to_sec1_point(false)` 得到 65 字节（0.13 及以前叫 `to_encoded_point`）；随机私钥用 `Generate::generate()`（0.14 起 `SecretKey::random` 已弃用）。
- **必须用 `sha3::Keccak256`，不能用 `Sha3_256`**：以太坊用的是原始 Keccak，与 NIST 标准 SHA3-256 的填充不同，结果完全不一样。这是本练习的重点知识点，会写进学习笔记。
- 备选：`secp256k1`（C 库绑定）—— 需要 C 编译环境，纯 Rust 的 `k256` 更省事；`alloy` —— 封装了全部推导，学不到东西，见前置设计。

### D3. 数据类型用定长字节数组
私钥 `[u8; 32]`、公钥 `[u8; 65]`、地址 `[u8; 20]`，不定义新的包装类型，与以太坊规范中的字节长度一一对应，读代码时一眼可见。

### D4. 错误处理
定义最小错误枚举（目前只有"无效私钥"一种），实现 `Display` 和 `std::error::Error`；不引入 `thiserror` 等依赖。

### D5. EIP-55 手写要点
哈希的输入是**小写十六进制字符串的 ASCII 字节**（40 个字符），而不是 20 个原始字节——这是常见错误，测试向量可以发现。十六进制转换复用现有 `hex` 依赖。

### D6. 演示与笔记
- `examples/01_address.rs`：先用 Hardhat 测试账户 #0 逐步打印各中间值（私钥、公钥、哈希、地址、校验和地址），再随机生成一个钱包并打印警告。
- `docs/learn/01-address.md`：中文讲解每一步的原因、Keccak 与 SHA3 的区别、EIP-55 的作用。

## Risks / Trade-offs

- [测试向量抄写错误导致"正确实现却测试失败"] → 失败时先对照第二个独立来源（EIP-55 原文、Hardhat 文档）核对向量，再改代码
- [k256 0.14 的 API 与网上旧教程（0.13）不一致，如随机生成函数的名称] → 以 docs.rs 上 0.14 的文档为准
- [ustc 镜像同步滞后，拉不到最新版本] → 临时使用 `--registry crates-io` 或调低版本，并在环境文档里记录
- [演示程序会打印随机私钥] → 只打印本次随机生成的私钥，并附带警告（spec 已约束）
