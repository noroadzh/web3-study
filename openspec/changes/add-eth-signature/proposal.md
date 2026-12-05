# Proposal

## Why

"用钱包登录"、确认"请求确实来自某个地址的主人"都依赖消息签名：服务器给出消息，用户钱包签名，服务器从签名恢复出地址并比对，全程不需要密码。这是用户将来在自己项目（如支持 OKB 的商城）里识别用户身份的基础，也是学习路线 B 的第 2 个练习，建立在练习 1 的地址推导之上。

## What Changes

- 新增练习文件夹 `exercises/02-eth-signature/`（package `ex02-eth-signature`，依赖 `ex01-eth-address`），包含：
  - EIP-191 个人消息哈希（`"\x19Ethereum Signed Message:\n" + 字节长度 + 消息`，Keccak-256）
  - 确定性签名（RFC 6979），输出 65 字节 r‖s‖v，v ∈ {27, 28}
  - 由消息 + 签名恢复签名者地址；验证签名是否来自指定地址
  - 拒绝非法签名：长度不是 65、v 非法、r/s 为 0 或超出范围、高 s 值（签名延展性）
  - 演示 `examples/demo.rs`：模拟一次"用钱包登录"，包括篡改后验证失败
  - 学习笔记 `README.md`
- 根 `README.md` 学习路线与目录结构加入练习 2

## Capabilities

### New Capabilities
- `eth-signature`: 以太坊个人消息签名（EIP-191 / `personal_sign`）——消息哈希、签名、恢复签名者地址、签名验证与非法签名拒绝

### Modified Capabilities
（无）—— 复用 `eth-address` 的地址推导，但不改变其需求

## Impact

- 新增：`exercises/02-eth-signature/` 下的 `Cargo.toml`、`src/lib.rs`、`examples/demo.rs`、`README.md`
- 依赖：`ex01-eth-address`（path）、`k256 0.14`（使用其 ECDSA 可恢复签名）、`sha3 0.12`、`hex`；无新的第三方 crate
- 文档：根 `README.md`
- 测试数据来自独立实现 Python `eth-account` 0.14.0，仅用 `uvx` 临时运行，不加入项目依赖
