# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/05-eth-event-logs/`：`Cargo.toml`（含 `[lints] workspace = true`）与带文件头注释的 `src/lib.rs`；验证：`cargo build -p ex05-eth-event-logs` 成功

## 2. 主题与解码（测试先行）

- [x] 2.1 先写失败测试：Transfer/Approval 主题、地址主题等于真实日志 topics[2]、解码主网真实 USDT 日志；再实现 `event_topic`、`address_topic`、`Log`、`Transfer`、`decode_erc20_transfer` 的正常路径，全部带文档注释，注释说明 topics 与 data 的分工；验证：测试通过，`cargo clippy -p ex05-eth-event-logs --all-targets -- -D warnings` 无警告，人工检查测试注释
- [x] 2.2 先写失败测试：其他事件、ERC-721 Transfer、data 31 字节、地址主题高位非零；再实现 `LogError` 与 D3 顺序的校验，注释说明每条规则的原因；验证：测试通过，clippy 无警告，人工检查测试注释

## 3. 演示与笔记

- [x] 3.1 编写 `examples/demo.rs`（完整注释）拆解真实日志并换算 USDT 金额；`README.md` 学习笔记；根 `README.md` 加入练习 5；验证：`cargo run -p ex05-eth-event-logs --example demo` 输出 201427.057547 USDT，链接有效

## 4. 集成检查

- [x] 4.1 `cargo test`、clippy、fmt 全部通过；文件头与测试注释合规；十六进制串只含公开数据

## Workflow follow-up

- 核对 → 提交推送 → 归档并同步 `eth-event-log` 主规格
