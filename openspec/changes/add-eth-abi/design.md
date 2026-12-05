# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-abi/spec.md`；用户已授权按推荐方案连续完成练习 3–9。
- 练习 3 的 EIP-1559 测试中已出现一段 transfer 调用数据，本练习解释并生成它。

## Goals / Non-Goals

**Goals:** 手写 ABI 头尾结构；解码时严格校验所有不可信输入；为练习 5（事件 data 解码）、6（EIP-712 字段编码）、8/9（合约调用与查询）提供可复用函数。

**Non-Goals:** bytes、数组、元组、int（有符号）、uintN（N<256）、超过 u128 的 uint256、packed 编码。

## Decisions

### D1. 文件夹
```
exercises/04-eth-abi/      package ex04-eth-abi（依赖 sha3、hex；[lints] workspace = true）
  src/lib.rs               Token、ParamType、AbiError、selector、encode、decode、encode_call、decode_call + 测试
  examples/demo.rs         逐 32 字节拆解 transfer 与 symbol() 返回值
  README.md
```

### D2. 值与类型
`Token { Address([u8;20]), Uint(u128), Bool(bool), FixedBytes32([u8;32]), String(String) }`，解码时用 `ParamType` 描述期望类型。shortcut：uint256 只支持到 u128（代币金额 18 位小数时可表示约 3.4×10²⁰ 个代币），超出时解码返回 `Overflow`，需要时再引入大整数。

### D3. 编码：先头后尾
遍历参数，静态参数直接写入头部；动态参数在头部写"偏移 = 头部总长 + 已写尾部长度"，内容追加到尾部。最后头部 ‖ 尾部。

### D4. 解码：每个读取都做边界检查
所有切片读取通过 `word(data, offset)` 辅助函数，越界返回 `AbiError::TooShort`；偏移和长度先转换为 usize 并用 `checked_add` 防溢出。校验规则逐条对应 spec。

### D5. 调用数据
`encode_call(signature, &[Token]) = selector ‖ encode`；`decode_call(signature, &[ParamType], data)` 先比对选择器再解码。

## Risks / Trade-offs

- [只支持部分类型] → 已列入 Non-Goals，README 说明 bytes/数组与 string 同属动态类型、规则相同
- [u128 上限] → D2 shortcut
