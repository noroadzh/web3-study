# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/08-eth-send-tx/`：`Cargo.toml`（含 `[lints] workspace = true`）与带文件头注释的 `src/lib.rs`；验证：`cargo build -p ex08-eth-send-tx` 成功

## 2. 回执解析（测试先行）

- [x] 2.1 先写失败单元测试：成功回执、status 0x0、缺少 gasUsed；再实现 `Receipt`、`SendError`、`parse_receipt`，全部带文档注释；验证：测试通过，`cargo clippy -p ex08-eth-send-tx --all-targets -- -D warnings` 无警告，人工检查测试注释

## 3. 构造、广播与等待（测试先行）

- [x] 3.1 先写失败集成测试 `tests/send.rs`：第一笔转账的构造、发送并核对哈希与 from、成功回执、不存在交易超时、连续两笔的余额与 nonce 变化、传统交易被接受、余额为零被拒；再实现 `build_transfer`、`send_raw`、`send_transfer`、`wait_for_receipt`，注释说明手续费与 nonce 的取法；验证：测试通过，clippy 无警告，人工检查测试注释，无残留 anvil 进程

## 4. 演示与笔记

- [x] 4.1 编写 `examples/demo.rs`（完整注释）在本地链上转账并展示交易哈希、回执与余额变化；`README.md` 学习笔记；根 `README.md` 加入练习 8；验证：在本地 Anvil 上运行演示显示成功回执，不打印私钥，链接有效

## 5. 集成检查

- [x] 5.1 `cargo test`、clippy、fmt 全部通过；文件头与测试注释合规；无残留 anvil 进程

## Workflow follow-up

- 核对 → 提交推送 → 归档并同步 `eth-send-tx` 主规格
