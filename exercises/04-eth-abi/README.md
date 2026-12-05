# 练习 4：ABI 编码——调用合约时 data 里装的是什么

代码：[`src/lib.rs`](src/lib.rs) ｜ 演示：[`examples/demo.rs`](examples/demo.rs)，运行 `cargo run -p ex04-eth-abi --example demo` ｜ 测试：`cargo test -p ex04-eth-abi`

## 一句话

**调用合约 = 给合约地址发一笔交易，data = 4 字节函数选择器 ‖ 按 32 字节对齐的参数。** 代币转账不是"转账"，而是调用代币合约的 `transfer` 函数，value 为 0。

## 函数选择器

选择器 = `Keccak256("transfer(address,uint256)")` 的前 4 字节 = `a9059cbb`。

- 签名必须是**规范形式**：不含空格、不含参数名、`uint` 要写成 `uint256`
- 只取 4 字节是为了省 gas；不同函数可能撞车，Solidity 编译器会保证同一合约内不冲突
- 区块浏览器能显示"Method: Transfer"，就是拿 data 前 4 字节去查选择器数据库

| 函数 | 选择器 |
|------|--------|
| `transfer(address,uint256)` | `a9059cbb` |
| `balanceOf(address)` | `70a08231` |
| `approve(address,uint256)` | `095ea7b3` |
| `transferFrom(address,address,uint256)` | `23b872dd` |
| `symbol()` / `decimals()` | `95d89b41` / `313ce567` |

## 参数编码

### 静态类型：每个参数占一个 32 字节槽

| 类型 | 编码 |
|------|------|
| address | 左侧补 12 个零字节 |
| uint256 | 大端序，左侧补零 |
| bool | 0 或 1 |
| bytes32 | 原样 |

### 动态类型（string、bytes、数组）：头部放偏移，尾部放内容

```
encode("Tether USD", "USDT")
[  0] 0x40       ← 第 1 个参数的内容在偏移 0x40
[ 32] 0x80       ← 第 2 个参数的内容在偏移 0x80
[ 64] 10         ← 尾部：长度 10
[ 96] "Tether USD" + 补零
[128] 4          ← 尾部：长度 4
[160] "USDT" + 补零
```

头部每个参数都恰好占 32 字节，所以任何参数的头部位置都能直接算出来；变长内容统一放到后面。

## 金额与小数位

链上没有小数。USDT 的 `decimals()` 是 6，所以 100 USDT 在链上是 `100 × 10⁶ = 100000000`；大多数代币是 18 位小数。**显示金额前必须先查 decimals**，否则会差上万亿倍。

## 解码必须严格校验

返回值和调用数据来自链上或他人，是不可信输入。本练习解码时拒绝：长度不足、地址高位非零、bool 不是 0/1、整数超范围、偏移越界、非法 UTF-8。偏移和长度相加时用 `checked_add`，防止恶意的超大值溢出后绕过边界检查。

## 测试数据从哪来

Python `eth-abi` 6.0.0 与 `eth-utils`（`uvx` 临时运行）生成选择器和编码结果，测试逐字节比较。

## 动手试试

1. 计算 `transfer(address, uint256)`（带空格）的选择器，和 `a9059cbb` 比较
2. 在 `encode` 里把 string 内容的"补零到 32 字节倍数"去掉，看哪些测试失败
3. 用 `decode` 解析练习 3 中那笔 EIP-1559 交易的 data 字段

## 本练习不涉及

bytes、数组、元组、有符号整数、超过 u128 的 uint256、`abi.encodePacked`。

## 下一步

练习 5：事件日志——代币转账成功后，链上留下的 Transfer 记录如何解码（确认收款的原理）。
