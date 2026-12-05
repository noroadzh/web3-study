# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/03-eth-transaction/`：`Cargo.toml`（含 `[lints] workspace = true`）、带文件头注释的 `src/lib.rs` 与 `src/rlp.rs`；验证：`cargo build -p ex03-eth-transaction` 成功

## 2. RLP（测试先行）

- [x] 2.1 先写失败测试：编码规范示例、长字符串、嵌套列表、整数编码；再实现 `rlp::encode` 与整数编码，全部类型/函数带文档注释，关键步骤注释前缀规则的原因；验证：测试通过，`cargo clippy -p ex03-eth-transaction --all-targets -- -D warnings` 无警告，人工检查测试注释
- [x] 2.2 先写失败测试：往返一致、截断、多余字节、两种非规范编码；再实现 `rlp::decode` 与整数解码（拒绝前导零）；验证：测试通过，clippy 无警告，人工检查测试注释

## 3. 交易签名（测试先行）

- [x] 3.1 先写失败测试：全零私钥报错、EIP-155 规范示例、Hardhat 传统交易；再实现 `TxError`、`sign_hash`、`LegacyTx`（签名哈希、签名、序列化）与 `tx_hash`，注释说明 EIP-155 的 v 计算与防重放原理；验证：测试通过，clippy 无警告，人工检查测试注释
- [x] 3.2 先写失败测试：两组 EIP-1559 向量（原始字节与交易哈希）；再实现 `Eip1559Tx`，注释说明类型字节与 maxFee/priorityFee 的含义；验证：测试通过，clippy 无警告，人工检查测试注释

## 4. 恢复发送者（测试先行）

- [x] 4.1 先写失败测试：恢复两种交易的发送者、截断交易与未知类型报错、高 s 被拒绝；再实现 `recover_from_hash` 与 `recover_sender`；验证：测试通过，clippy 无警告，人工检查测试注释

## 5. 演示、笔记与路线

- [x] 5.1 编写 `examples/demo.rs`（带完整注释）逐步展示交易字段、签名哈希、原始字节、交易哈希与恢复出的发送者；验证：`cargo run -p ex03-eth-transaction --example demo` 输出的交易哈希为 `7d4c13ed…ea87`，不打印私钥
- [x] 5.2 编写 `README.md` 学习笔记；根 `README.md` 学习路线改写为 0–9 共 10 个练习，目录结构与运行命令加入练习 3；验证：命令按原样运行成功，所有相对链接指向存在的文件

## 6. 集成检查

- [x] 6.1 `cargo test`、`cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` 全部通过；每个 `.rs` 以 `//!` 开头、每个 `#[test]` 上方有 `///`；64 位十六进制串只包含公开数据

## Workflow follow-up

- `/openspec-verify-change` 核对 → 提交推送 → `/openspec-archive-change` 归档并同步 `eth-transaction` 主规格
