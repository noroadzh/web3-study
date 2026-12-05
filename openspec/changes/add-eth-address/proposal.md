# Proposal

## Why

用户的目标是在自己的项目里接入 Web3（如支持 OKB 等币的商城），选择"先看懂底层、再在项目里用"的学习路线。
钱包地址是一切链上交互（收款、查余额、确认付款）的起点；OKB 所在的 X Layer 与以太坊兼容，地址规则相同。
因此第一个练习是：用 Rust 亲手实现"私钥 → 以太坊地址"的推导，并用公开数据验证。

## What Changes

- 新增库入口 `src/lib.rs` 和模块 `eth::address`（`src/eth/address.rs`），实现：
  - 私钥 → 未压缩公钥（secp256k1，65 字节）
  - 公钥 → 地址（去掉 `0x04` 前缀 → Keccak-256 → 取后 20 字节）
  - EIP-55 校验和地址（手写实现）
  - 安全随机生成私钥
  - 无效私钥（如全 0、超出曲线阶）返回错误而不是 panic
- 新增演示 `examples/01_address.rs`：逐步打印推导过程的中间结果
- 新增中文学习笔记 `docs/learn/01-address.md`
- 新增依赖 `k256`、`sha3`（只用其椭圆曲线运算与 Keccak-256 原语，推导规则自己写）
- 现有迷你区块链 `src/main.rs` 不变

## Capabilities

### New Capabilities
- `eth-address`: 以太坊兼容链的密钥与地址推导——私钥生成与校验、公钥推导、地址计算、EIP-55 校验和格式

### Modified Capabilities
（无）

## Impact

- 代码：新增 `src/lib.rs`、`src/eth/mod.rs`、`src/eth/address.rs`、`examples/01_address.rs`
- 依赖：`Cargo.toml` 新增 `k256`、`sha3`
- 文档：新增 `docs/learn/01-address.md`；README 学习路线中标注练习进度
- 不涉及网络、不连接任何链；测试只使用公开的测试私钥
