# Design

## Context

- 动机见 proposal.md；需求与场景见 `specs/eth-signature/spec.md`；前置讨论见 `docs/superpowers/specs/2026-12-06-eth-signature-design.md`。
- 已有 `exercises/01-eth-address`（`ex01_eth_address`）：`public_key_from_private`、`address_from_public`、`to_checksum`、`generate_private_key`。
- workspace 已启用文档注释 lint；新练习按 `CLAUDE.md` 的练习组织与注释规范编写。

## Goals / Non-Goals

**Goals:**
- 以太坊特有规则（EIP-191 前缀、v 换算、签名编解码与校验顺序、低 s 规则）全部手写并逐行注释
- 与 `eth-account` 0.14.0 生成的签名逐字节一致

**Non-Goals:**
- 不修改 `ex01-eth-address`
- 不实现服务器端 nonce 存储与过期（只在笔记中说明防重放的原理）

## Decisions

### D1. 文件夹与依赖
```
exercises/02-eth-signature/      package ex02-eth-signature
  Cargo.toml                     ex01-eth-address = { path = "../01-eth-address" }、k256 0.14、sha3 0.12、hex 0.4；[lints] workspace = true
  src/lib.rs                     hash_message / sign_message / recover_address / verify_message + 测试
  examples/demo.rs               模拟"用钱包登录"
  README.md                      学习笔记
```
地址推导直接调用练习 1，体现"后面的练习复用前面的练习"。

### D2. k256 0.14 的 ECDSA 接口
- 签名：`k256::ecdsa::SigningKey::from_slice` → `sign_prehash_recoverable(&hash)`，得到 `(Signature, RecoveryId)`；k256 内部使用 RFC 6979 生成确定性随机数，并自动把 s 规范化到低半区。
- 恢复：`VerifyingKey::recover_from_prehash(&hash, &signature, recovery_id)`，再转成 65 字节未压缩公钥交给 `ex01_eth_address::address_from_public`。
- 传入的是**预先算好的哈希**（prehash），因为以太坊自己定义了哈希方式（EIP-191 + Keccak-256），不能让库再用 SHA-256 哈希一次。
- 具体函数名以 docs.rs 上 ecdsa 0.17 / k256 0.14 为准（已确认存在 `sign_prehash_recoverable`、`recover_from_prehash`、`normalize_s`）。

### D3. 签名解析的校验顺序
`recover_address` 按"由外到内"校验，每一步对应一个错误变体：
1. 长度必须是 65 → 否则 `InvalidLength`
2. v ∈ {27, 28} 减 27；∈ {0, 1} 原样 → 恢复 ID；其他 → `InvalidV`
3. r‖s 交给 `Signature::from_slice`：r、s 为 0 或 ≥ n 时报错 → `InvalidSignature`
4. s > n/2（`signature.normalize_s() != signature`）→ `HighS`
5. 恢复公钥失败 → `RecoveryFailed`

### D4. 错误类型
`SignatureError` 枚举：`InvalidPrivateKey`、`InvalidLength`、`InvalidV`、`InvalidSignature`、`HighS`、`RecoveryFailed`；实现 `Display` 与 `std::error::Error`，不引入新依赖。`verify_message` 返回 `bool`，任何错误都视为不通过。

### D5. 演示中的随机 nonce
用 `ex01_eth_address::generate_private_key()` 产生的 32 字节（操作系统安全随机数）取前 8 字节作为 nonce，避免为演示新增随机数依赖；注释说明真实服务需一次性使用并设置过期时间。

### D6. 测试数据来源
由 Python `eth-account` 0.14.0（以太坊 Python 生态的签名库）生成，`uvx` 临时运行、不进入项目：
```python
from eth_account import Account
from eth_account.messages import encode_defunct, _hash_eip191_message
KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"  # Hardhat #0（公开）
for msg in ["hello world", "hello web3", "你好，Web3"]:
    m = encode_defunct(text=msg); s = Account.sign_message(m, KEY)
    print(msg, _hash_eip191_message(m).hex(), s.signature.hex(), Account.recover_message(m, signature=s.signature))
```
高 s 用例由测试代码自行构造（s' = n − s，v 翻转），不依赖外部数据。

## Risks / Trade-offs

- [k256 的 RFC 6979 实现与 eth-account 的结果不一致] → 两者都遵循 RFC 6979，理论上应一致；若不一致，先比对 EIP-191 哈希（单独有测试），再检查是否误用了非 prehash 接口
- [`normalize_s` 的语义在 ecdsa 0.17 与旧版不同（旧版返回 `Option`）] → 以 0.17 源码为准，测试中构造高 s 签名验证判断逻辑
- [演示 nonce 复用练习 1 的私钥生成函数，语义上不直观] → 在注释中说明它只是借用安全随机源
