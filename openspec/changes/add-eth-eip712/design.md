# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-eip712/spec.md`；用户已授权按推荐方案连续完成练习 3–9。
- 可复用：`ex03_eth_transaction::{sign_hash, recover_from_hash}`（对 32 字节哈希签名/恢复，含低 s 校验）、`ex04_eth_abi::{uint_word, address_word}`。

## Goals / Non-Goals

**Goals:** 手写类型哈希、域分隔符、结构体哈希、摘要；字段编码规则（静态 → 32 字节、string → 哈希、结构体 → 递归哈希）清晰可读；为商城订单提供可直接使用的签名/验证。

**Non-Goals:** 从 JSON 自动解析任意类型定义（types 字典）、数组、bytes、bool、int、域的可选字段 salt、`eth_signTypedData` 的 JSON 格式。

## Decisions

### D1. 文件夹
```
exercises/06-eth-eip712/   package ex06-eth-eip712
  Cargo.toml               ex03-eth-transaction、ex04-eth-abi(path)、sha3、hex；dev 依赖 ex01；[lints] workspace = true
  src/lib.rs               Value、Domain、type_hash、hash_struct、digest、sign_digest、recover_digest、Order + 测试
  examples/demo.rs         商城下单签名与服务器验证
  README.md
```

### D2. 不做通用类型解析，类型字符串手写
通用实现需要解析 types 字典并按依赖排序，代码量大且偏离"理解规则"的目标。本练习由调用者给出类型字符串（如 `"Mail(Person from,Person to,string contents)Person(string name,address wallet)"`），`type_hash` 只做 Keccak；拼接规则在注释和 README 中讲清，并由规范示例的类型哈希验证。

### D3. 字段值
`Value { Uint(u128), Address([u8;20]), String(String), Struct([u8;32]) }`，`Struct` 存放已算好的子结构体哈希（由调用者先算子结构体）。`hash_struct(type_hash, &[Value])` 按字段顺序编码。

### D4. 域与订单
`Domain { name, version, chain_id: u64, verifying_contract }` 提供 `separator()`。商城订单 `Order { order_id, buyer, token, amount, deadline }` 提供 `struct_hash()`，作为"如何为自己的业务定义 EIP-712 结构体"的范例。

### D5. 签名格式
`sign_digest(key, digest) -> [u8; 65]`（r‖s‖v，v = 恢复 ID + 27，与钱包 `eth_signTypedData_v4` 输出一致）；`recover_digest(digest, sig: &[u8])` 校验长度与 v 后调用 `recover_from_hash`。

## Risks / Trade-offs

- [类型字符串手写可能出错] → 测试中所有类型哈希与规范/eth-account 对照；README 给出拼接规则
- [不支持数组等类型] → Non-Goals，README 说明
