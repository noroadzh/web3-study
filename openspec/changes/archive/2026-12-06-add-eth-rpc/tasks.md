# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/07-eth-rpc/`：`Cargo.toml`（ureq、serde_json、hex，含 `[lints] workspace = true`）与带文件头注释的 `src/lib.rs`；验证：`cargo build -p ex07-eth-rpc` 成功

## 2. 编解码与响应处理（测试先行）

- [x] 2.1 先写失败测试：quantity 编码与解析、非法数值、data 解析、三种 JSON-RPC 响应；再实现 `quantity`、`parse_quantity`、`parse_data`、`address_hex`、`parse_response`、`RpcError`，全部带文档注释，注释说明"无前导零"等格式规则的原因；验证：测试通过，`cargo clippy -p ex07-eth-rpc --all-targets -- -D warnings` 无警告，人工检查测试注释

## 3. 客户端与测试节点（测试先行）

- [x] 3.1 先写失败的集成测试 `tests/node.rs`：测试节点启动与释放、全新节点的链状态、不存在的交易、未知方法与无法连接；再实现 `anvil::TestNode` 与 `Client`（call、chain_id、block_number、get_balance、get_transaction_count、gas_price、get_transaction）；验证：集成测试通过，clippy 无警告，人工检查测试注释

## 4. 演示、笔记与文档

- [x] 4.1 编写 `examples/demo.rs`（完整注释）；`README.md` 学习笔记；环境文档补充 Foundry 安装；根 `README.md` 加入练习 7；验证：在本地 Anvil 上运行演示输出链 ID 31337 与 10000 ETH，用以太坊主网公共节点（`RPC_URL=https://ethereum-rpc.publicnode.com`）运行演示输出链 ID 1，链接有效

## 5. 集成检查

- [x] 5.1 `cargo test`、clippy、fmt 全部通过；文件头与测试注释合规；测试结束后没有残留的 anvil 进程

## Workflow follow-up

- 核对 → 提交推送 → 归档并同步 `eth-rpc` 主规格
