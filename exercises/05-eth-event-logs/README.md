# 练习 5：事件日志——确认"用户付款了"的原理

代码：[`src/lib.rs`](src/lib.rs) ｜ 演示：[`examples/demo.rs`](examples/demo.rs)，运行 `cargo run -p ex05-eth-event-logs --example demo` ｜ 测试：`cargo test -p ex05-eth-event-logs`

## 一句话

**代币转账成功后，代币合约会留下一条 Transfer 日志；按"代币合约 + Transfer 主题 + to = 我的地址"过滤日志，就能找到所有付给我的款。**

## 一条日志的结构

以主网真实的 USDT 转账为例（区块 26565490，交易 `0x4b1f…b5cd`）：

| 字段 | 内容 | 含义 |
|------|------|------|
| address | `0xdAC1…1ec7` | 发出事件的合约 = USDT 合约 |
| topics[0] | `0xddf252ad…3ef` | Keccak256("Transfer(address,address,uint256)")：事件主题 |
| topics[1] | `0x000…aef2ad7a…d41e` | from（indexed 参数） |
| topics[2] | `0x000…b4ef300b…bfc8` | to（indexed 参数） |
| data | `0x…2ee5fcfb8b` | amount = 201427057547 → 201427.057547 USDT |

### topics 与 data 的分工

- 合约里标了 `indexed` 的参数放进 **topics**，节点会为它们建索引，可以按值过滤（"只要 to = 我的地址"）
- 其余参数按 ABI 编码（练习 4）放进 **data**，不能被过滤，但更省 gas
- topics 最多 4 个：topic0 是事件主题，所以最多 3 个 indexed 参数

## 三个必须做的检查

1. **topic0 必须是 Transfer**：`Approval(owner, spender, value)` 的结构和 Transfer 完全一样（3 个主题 + 32 字节 data）。不查 topic0，就会把"授权"当成"付款"
2. **必须恰好 3 个主题**：ERC-721（NFT）的 Transfer 签名相同、topic0 相同，但 tokenId 也是 indexed，共 4 个主题、data 为空
3. **address 必须是你认可的代币合约**：任何人都能部署一个"假 USDT"合约并发出 Transfer 事件。收款时只认 USDT 官方合约地址（练习 9 会用到）

## 日志在什么时候算数

- 只有**成功**的交易才会留下日志；失败（revert）的交易没有日志
- 区块可能被重组（reorg），节点返回的日志会带 `removed: true`；所以收款要等若干个**确认数**再入账（练习 9）

## 测试数据从哪来

主网真实日志由公共节点 `eth_getLogs` 取得并写死在测试中；事件主题、地址校验和、金额由 Python `eth-utils` 独立算出。ERC-721 等非法情况由它修改构造。

## 动手试试

1. 删掉 `decode_erc20_transfer` 里的"关卡 1"，看 `rejects_other_events` 如何失败
2. 计算 `Transfer(address,address,uint256)` 的前 4 字节，和练习 4 中 `transfer` 的选择器 `a9059cbb` 比较——为什么不一样？（提示：大小写）
3. 把演示里的金额换算改成 18 位小数（大多数代币），看结果差多少

## 下一步

练习 6：结构化签名（EIP-712）——商城订单、代币授权的签名格式。
