# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-transaction/spec.md`。
- 用户已授权按推荐方案连续完成剩余练习（3–9），不再逐项确认。
- 可复用：`ex01_eth_address::address_from_public`；练习 2 的签名函数内置 EIP-191 前缀，不能直接用于交易，因此本练习自建并公开"对 32 字节哈希签名/恢复"的函数。

## Goals / Non-Goals

**Goals:** RLP 与两种交易格式全部手写；与 eth-account 逐字节一致；为练习 6、8 提供可复用的签名与交易构造。

**Non-Goals:** EIP-2930（type 1）、EIP-4844（type 3）交易；非空 accessList；合约创建交易的地址计算；超过 u128 的数值。

## Decisions

### D1. 文件夹结构
```
exercises/03-eth-transaction/    package ex03-eth-transaction
  Cargo.toml                     ex01-eth-address(path)、k256 0.14、sha3 0.12、hex 0.4；[lints] workspace = true
  src/rlp.rs                     Item（Bytes / List）、encode、decode、整数编解码、RlpError
  src/lib.rs                     LegacyTx、Eip1559Tx、sign_hash、recover_from_hash、tx_hash、recover_sender、TxError + 测试
  examples/demo.rs               逐步展示一笔 EIP-1559 交易的字段、签名哈希、原始字节与交易哈希
  README.md                      学习笔记
```
RLP 单独成文件：它是独立的编码规则，也便于练习 8 调试。

### D2. 数值类型
nonce、gas 用 `u64`；gasPrice、各类费用、value 用 `u128`（最大约 3.4×10³⁸ wei，远超实际所需）。shortcut：不支持完整 uint256，需要时再引入大整数类型。

### D3. `to` 用 `Option<[u8; 20]>`
`None` 表示合约创建，RLP 编码为空串；本练习不计算新合约地址。

### D4. 签名与恢复
- `sign_hash(key, hash) -> ([u8; 64], u8)`：k256 `sign_prehash_recoverable`，返回 r‖s 与恢复 ID（0/1）。
- `recover_from_hash(hash, rs, recovery_id) -> [u8; 20]`：先检查低 s（EIP-2，交易必须低 s），再 `recover_from_prehash`，地址复用练习 1。
- 签名后的 r、s 写入 RLP 时按**整数**编码：去掉前导零。这是手写最容易出错的地方，测试向量可发现。

### D5. 恢复发送者
首字节 ≥ 0xc0 → 传统交易（9 个字段，v ≥ 35 时按 EIP-155 求 chainId 与恢复 ID，v 为 27/28 时为 EIP-155 之前的旧格式）；首字节 0x02 → EIP-1559（12 个字段）；其他 → 不支持的类型。重建签名数据后用 D4 恢复。

### D6. RLP 解码的规范性检查
拒绝：截断、末尾多余字节、单字节 < 0x80 却加 0x81 前缀、长度 < 56 却用长格式、长格式长度有前导零；整数字段拒绝前导零。这些检查保证"同一笔交易只有一种编码"，从而交易哈希唯一。

## Risks / Trade-offs

- [r/s 前导零处理错误导致部分签名编码错误（约 1/256 概率出现）] → 测试覆盖多组向量；README 说明
- [u128 无法表示极大数值] → 已在 D2 标注 shortcut
