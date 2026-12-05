# 练习 7：读取链上数据（JSON-RPC）

代码：[`src/lib.rs`](src/lib.rs)（客户端与编解码）、[`src/anvil.rs`](src/anvil.rs)（本地测试节点） ｜ 集成测试：[`tests/node.rs`](tests/node.rs) ｜ 演示：[`examples/demo.rs`](examples/demo.rs) ｜ 测试：`cargo test -p ex07-eth-rpc`

## 一句话

**程序和区块链对话的方式：向节点发 HTTP POST，内容是 JSON-RPC 请求。** 钱包、区块浏览器、商城后端都一样。

## 一次调用长什么样

```
POST http://127.0.0.1:8545
{"jsonrpc":"2.0","id":1,"method":"eth_getBalance","params":["0xf39f…2266","latest"]}

{"jsonrpc":"2.0","id":1,"result":"0x21e19e0c9bab2400000"}     ← 成功：10000 ETH
{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}   ← 失败
```

## 常用方法

| 方法 | 用途 | 本练习函数 |
|------|------|------------|
| `eth_chainId` | 链 ID（主网 1，Anvil 31337） | `chain_id` |
| `eth_blockNumber` | 最新区块号 | `block_number` |
| `eth_getBalance` | 原生币余额（wei） | `get_balance` |
| `eth_getTransactionCount` | nonce：下一笔交易的序号 | `get_transaction_count` |
| `eth_gasPrice` | 建议 Gas 价格 | `gas_price` |
| `eth_getTransactionByHash` | 查交易（不存在时为 null） | `get_transaction` |
| `eth_sendRawTransaction` / `eth_getTransactionReceipt` | 发交易、查回执 | 练习 8 |
| `eth_getLogs` / `eth_getBlockByNumber` | 查日志、查区块 | 练习 9 |

## 两种十六进制格式

| 格式 | 用于 | 规则 | 例子 |
|------|------|------|------|
| quantity | 数字（余额、区块号、nonce） | `0x` + 最短十六进制，无前导零 | `0x0`、`0x1a` |
| data | 字节（地址、哈希、调用数据） | `0x` + 偶数个十六进制数字，可有前导零 | `0x`、`0x00ab` |

`0x01` 不是合法的 quantity，`0xabc` 不是合法的 data——解析时都要拒绝，否则同一个值有多种写法。

## 三类错误要分开处理

| 错误 | 例子 | 怎么办 |
|------|------|--------|
| 网络错误 | 节点宕机、超时 | 稍后重试、换节点 |
| 节点错误 | 方法不存在、余额不足、nonce 太低 | 修正请求，重试无用 |
| 响应无效 | 返回了网页而不是 JSON | 节点配置有问题 |

## 本地测试节点 Anvil

Anvil 在本机模拟一条以太坊链：链 ID 31337，10 个测试账户各 10000 ETH（私钥公开，和 Hardhat 相同），交易立即出块。
`anvil::TestNode::start()` 每次在空闲端口启动一条全新的链，用完自动关闭，所以测试结果稳定、互不干扰、不花一分钱。

安装：`curl -L https://foundry.paradigm.xyz | bash && ~/.foundry/bin/foundryup`

## 连接真实网络

演示程序可以通过环境变量连接任何节点：

```bash
anvil                                                    # 终端 1：本地链
cargo run -p ex07-eth-rpc --example demo                 # 终端 2：读取本地链

RPC_URL=https://ethereum-rpc.publicnode.com ADDRESS=0xdAC17F958D2ee523a2206206994597C13D831ec7 \
  cargo run -p ex07-eth-rpc --example demo               # 读取以太坊主网
```

X Layer（OKB 所在链）同样兼容以太坊 JSON-RPC，把 `RPC_URL` 换成它的节点地址即可（地址以 OKX 官方文档为准）。公共节点通常有限流，生产环境建议使用自己的节点或付费节点服务。

## 动手试试

1. 启动 `anvil` 后用 `curl` 手动发一次 `eth_blockNumber` 请求，对照本练习的代码
2. 把 `parse_quantity` 的前导零检查删掉，看哪个测试失败
3. 用演示程序查询主网上 USDT 合约地址的 ETH 余额

## 下一步

练习 8：发送交易——构造、签名（练习 3）、广播、等待回执。
