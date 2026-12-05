# 练习 6：结构化数据签名（EIP-712）

代码：[`src/lib.rs`](src/lib.rs) ｜ 演示：[`examples/demo.rs`](examples/demo.rs)，运行 `cargo run -p ex06-eth-eip712 --example demo` ｜ 测试：`cargo test -p ex06-eth-eip712`

## 一句话

**EIP-712 让用户签一份"结构化的数据"（订单、授权），钱包逐字段展示，签名绑定到具体的应用、链和合约。**

## 为什么不用练习 2 的个人消息签名

| | 个人消息（EIP-191） | 结构化数据（EIP-712） |
|---|---|---|
| 钱包里看到 | 一段文字或十六进制 | 逐字段：订单号、金额、截止时间… |
| 服务器/合约验证 | 要自己解析文字，容易出错 | 每个字段都有类型，精确比对 |
| 防跨应用、跨链重放 | 要自己在文字里写 | 域分隔符自动绑定应用、链 ID、合约 |

商城订单确认、代币授权（ERC-2612 permit）、交易所链下挂单都用 EIP-712。

## 签名摘要怎么算

```
摘要 = Keccak256( 0x19 ‖ 0x01 ‖ 域分隔符 ‖ 结构体哈希 )
```

### 1. 类型哈希：把"结构长什么样"固定下来

```
Keccak256("Order(uint256 orderId,address buyer,address token,uint256 amount,uint256 deadline)")
```

字段名、类型、顺序任何一处不同，类型哈希就不同，签名就对不上。
引用其他结构体时，被引用的定义按字母序追加在末尾：
`Mail(Person from,Person to,string contents)Person(string name,address wallet)`

### 2. 结构体哈希：每个字段压成 32 字节

| 字段类型 | 编码 |
|----------|------|
| uint256、address | ABI 编码（练习 4），32 字节 |
| string | Keccak256(内容)——变长内容先哈希成定长 |
| 嵌套结构体 | 它自己的结构体哈希（递归） |

结构体哈希 = Keccak256(类型哈希 ‖ 字段1 ‖ 字段2 ‖ …)

### 3. 域分隔符：签名只在这里有效

域本身也是一个结构体：`EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)`。
- **chainId**：测试网签的订单拿到主网无效（演示中"拿到 chainId 1 使用"失败）
- **verifyingContract**：签给 A 合约的授权不能被 B 合约使用
- **version**：应用升级签名格式时改版本号，旧签名自动失效

### 4. 0x19 0x01 前缀

`0x19` 与练习 2 同源，保证签名数据不可能被当成交易；`0x01` 是 EIP-191 为结构化数据分配的版本号。

## 安全要点

- 订单里放 **deadline**：签名过期后不再接受，避免签名被长期挪用
- 服务器要记录**已使用的订单号**（或在合约里用 nonce），防止同一个签名被重复提交
- 验证时用**服务器自己保存的订单数据**重新计算摘要，不要直接相信客户端传来的摘要

## 测试数据从哪来

- Mail 示例：EIP-712 规范原文给出了类型哈希、域分隔符、结构体哈希、摘要与签名（私钥为 Keccak256("cow")）
- 商城订单：Python `eth-account` 0.14.0 的 `encode_typed_data` 生成摘要与签名

## 动手试试

1. 把 `ORDER_TYPE` 里的 `uint256 orderId` 改名为 `uint256 id`，看哪些测试失败、为什么
2. 把 `hash_struct` 中 string 的编码改成直接放内容（不哈希），看规范示例如何失败
3. 在演示中增加"把 deadline 延长一年"的攻击，观察验证结果

## 本练习不涉及

从 JSON 自动解析任意类型定义、数组、bytes、bool、有符号整数、域的 salt 字段。

## 下一步

练习 7：连接区块链节点（JSON-RPC），读取余额、nonce 和交易。
