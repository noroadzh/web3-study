# 练习 2：消息签名与恢复签名者 —— 设计

## 背景与目的

用户目标：先看懂底层，再在自己的项目（如支持 OKB 的商城）里使用 Web3。学习路线 B 的第 2 个练习。
消息签名是"用钱包登录"和"证明请求来自某地址的主人"的基础：服务器给出一段消息 → 用户钱包签名 → 服务器从签名恢复出地址并比对，全程不需要密码。

## 目标

- 手写 EIP-191 个人消息签名规则（`personal_sign`）：前缀包装、哈希、65 字节 r‖s‖v 编码
- 由消息 + 签名恢复签名者地址（复用练习 1 的地址推导），并据此验证签名
- 拒绝格式错误和可被篡改的签名（长度、v 取值、r/s 范围、高 s 值）
- 结果与独立实现（Python `eth-account` 0.14.0）逐字节一致

## 非目标

- EIP-712 结构化签名（需要先学 ABI 编码，放到练习 4 之后）
- 交易签名（练习 3）
- 完整的 Sign-In with Ethereum（EIP-4361）消息格式与服务器端 nonce 存储、过期管理

## 反目标

- 手写 ECDSA 签名/恢复的椭圆曲线数学（用 k256，与练习 1 原则一致）
- 签名使用非确定性随机数（必须是 RFC 6979 确定性签名，否则无法与其他实现对照，也有泄露私钥的风险）
- 接受高 s 值签名（同一消息可构造出两个都"有效"的签名，即签名延展性）

## 方案对比

| 方案 | 说明 | 结论 |
|------|------|------|
| 底层数学用 k256，以太坊规则手写 | k256 0.14 提供 `sign_prehash_recoverable` / `recover_from_prehash`；前缀、哈希、v 的换算、签名编解码、校验手写 | **采用**（与练习 1 一致） |
| 全部手写 ECDSA | — | 放弃：安全风险大，偏离学习重点 |
| 用 alloy 的 `sign_message` | 一行完成 | 放弃：学不到规则 |

## 设计

### 文件夹（遵循练习组织规范）

```
exercises/02-eth-signature/      package ex02-eth-signature
  Cargo.toml                     依赖 ex01-eth-address（path）、k256、sha3、hex；[lints] workspace = true
  src/lib.rs                     签名、恢复、验证与测试
  examples/demo.rs               模拟一次"用钱包登录"
  README.md                      学习笔记
```

### 对外函数（大致）

- `hash_message(message: &[u8]) -> [u8; 32]`：`Keccak256("\x19Ethereum Signed Message:\n" + 消息字节长度的十进制 + 消息)`
- `sign_message(private_key: &[u8; 32], message: &[u8]) -> Result<[u8; 65], SignatureError>`：输出 r‖s‖v，v ∈ {27, 28}
- `recover_address(message: &[u8], signature: &[u8]) -> Result<[u8; 20], SignatureError>`：接受 v ∈ {27, 28}，也接受部分硬件钱包输出的 {0, 1}
- `verify_message(message: &[u8], signature: &[u8], expected: &[u8; 20]) -> bool`
- `SignatureError`：无效私钥、签名长度不是 65、v 取值非法、r/s 超出范围或为 0、高 s 值、无法恢复公钥

### 关键规则

- 前缀里的长度是**字节数**（UTF-8），不是字符数：`你好，Web3` 是 7 个字符、13 个字节
- 以太坊签名 v = 恢复 ID + 27（历史原因，源自比特币）
- 低 s 规则（EIP-2）：s 必须 ≤ n/2；签名时 k256 会自动规范化，验证时必须拒绝高 s

### 演示

服务器生成带随机 nonce 的登录消息（nonce 用密码学安全随机数）→ 用 Hardhat 账户 #0 签名 → 服务器恢复地址并与声称的地址比对 → 再演示篡改消息后验证失败。演示不打印任何私钥。

## 验证数据（由 eth-account 0.14.0 生成，Hardhat 账户 #0 签名）

私钥 `0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80` → 地址 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`

| 消息 | EIP-191 哈希 | 签名（r‖s‖v） |
|------|--------------|----------------|
| `hello world` | `d9eba16ed0ecae432b71fe008c98cc872bb4cc214d3220a36f365326cf807d68` | `a461f509887bd19e312c0c58467ce8ff8e300d3c1a90b608a760c5b80318eaf15fe57c96f9175d6cd4daad4663763baa7e78836e067d0163e9a2ccf2ff753f5b1b` |
| `hello web3` | `e3e360a2dfdc192aab166c39d3a71be74e5c4dd62e634696bd60abc215aae8c8` | `8be4467bc8e7dd3aea9a1b7547842c16e545b428eba9ea3f8f66083fab48ed777817da61b9fea629899f49871dbac8cc227ff93d9c7d04b033bd8b87829906ab1c` |
| `你好，Web3` | `5dce622a2b7df3b5fb6dde6a96213443a8c23c858636f2406ef2749a31cff6ce` | `81a22ac7c3b957452119a7ff92195090a617922b7205fa26293bd32a6d352e873b200eed2d18114af3d4cbd7e7a2f1d46aa4f41131765a0fd207fa1c09b437271b` |

生成脚本：`uvx --from eth-account python -I vectors.py`（脚本内容见 OpenSpec 变更的 design.md）。

## 留给实现者决定

- `SignatureError` 各变体的具体命名
- 演示中登录消息的具体文字
