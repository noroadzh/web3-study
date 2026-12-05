# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/09-eth-payment-watch/`：`Cargo.toml`（含 `[lints] workspace = true`）与带文件头注释的 `src/lib.rs`；验证：`cargo build -p ex09-eth-payment-watch` 成功

## 2. 日志解析与确认数（测试先行）

- [x] 2.1 先写失败单元测试：RPC 日志转 `Log`、`removed` 日志被忽略、确认数计算与是否达标；再实现 `Payment`、`Asset`、`WatchError`、`parse_rpc_log`、`confirmations`、`is_confirmed`，全部带文档注释；验证：测试通过，`cargo clippy -p ex09-eth-payment-watch --all-targets -- -D warnings` 无警告，人工检查测试注释

## 3. 扫描与等待（测试先行）

- [x] 3.1 先写失败集成测试 `tests/watch.rs`：原生币一笔付款、部署最小 ERC-20 后代币付款、确认数随 `evm_mine` 增加、等待确认成功、等待超时；再实现 `scan_native_payments`、`scan_token_payments`、`wait_until_confirmed`，注释说明过滤与确认数取法；验证：测试通过，clippy 无警告，人工检查测试注释，无残留 anvil 进程

## 4. 演示与笔记

- [x] 4.1 编写 `examples/demo.rs`（完整注释）展示原生币付款扫描与确认数；`README.md` 学习笔记；根 `README.md` 加入练习 9；验证：本地 Anvil 上演示能扫到付款，不打印私钥，链接有效

## 5. 集成检查

- [x] 5.1 `cargo test`、clippy、fmt 全部通过；文件头与测试注释合规；无残留 anvil 进程

## Workflow follow-up

- 核对 → 提交推送 → 归档并同步 `eth-payment-watch` 主规格
