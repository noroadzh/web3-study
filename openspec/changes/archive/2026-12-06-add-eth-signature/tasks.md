# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/02-eth-signature/`：`Cargo.toml`（package `ex02-eth-signature`，依赖 `ex01-eth-address` path、`k256 0.14`、`sha3 0.12`、`hex 0.4`，`[lints] workspace = true`）与带文件头注释（学什么、怎么运行）的 `src/lib.rs`；验证：`cargo build -p ex02-eth-signature` 成功，`cargo clippy -p ex02-eth-signature --all-targets -- -D warnings` 无警告

## 2. EIP-191 消息哈希（测试先行）

- [x] 2.1 先写失败测试：`hello world`、`你好，Web3`（13 字节）两个哈希向量；再实现 `hash_message`，带文档注释与"长度按字节计"等关键步骤注释，测试注明规则与数据来源（eth-account 0.14.0）；验证：2 个测试通过，clippy 无警告，人工检查测试注释

## 3. 签名（测试先行）

- [x] 3.1 先写失败测试：全零私钥返回错误；再定义 `SignatureError`（全部变体带文档注释，实现 `Display` + `Error`）与 `sign_message` 的私钥校验；验证：测试通过，clippy 无警告
- [x] 3.2 先写失败测试：三组签名向量（v=27、v=28、中文）逐字节一致，且签名的 s ≤ n/2；再实现 prehash 可恢复签名与 r‖s‖v 编码（注释说明为何用 prehash、为何 v = 恢复 ID + 27）；验证：测试通过，clippy 无警告，人工检查测试注释

## 4. 恢复地址与非法签名（测试先行）

- [x] 4.1 先写失败测试：三组向量恢复出 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`、v 改为 0 仍可恢复；再实现 `recover_address`（复用 `ex01_eth_address::address_from_public`）；验证：测试通过，clippy 无警告
- [x] 4.2 先写失败测试：长度 64/66、v=29、r 全 0、高 s（s' = n − s 且翻转 v）分别返回对应错误；再按 design D3 的顺序实现校验，每一步注释"为什么要拒绝"（特别是签名延展性）；验证：测试通过，clippy 无警告，人工检查测试注释

## 5. 验证签名（测试先行）

- [x] 5.1 先写失败测试：正确签名通过；消息改为 `hello World`、期望地址不符、签名 r 改一个字节均不通过；再实现 `verify_message`；验证：测试通过，clippy 无警告，人工检查测试注释

## 6. 演示与学习笔记

- [x] 6.1 编写 `examples/demo.rs`（文件头、函数文档注释、关键步骤注释）：服务器生成带随机 nonce 的登录消息 → Hardhat 账户 #0 签名 → 恢复并比对地址 → 篡改消息后验证失败；不打印私钥；验证：`cargo run -p ex02-eth-signature --example demo` 显示登录成功与篡改失败，输出中不含私钥十六进制，clippy 无警告
- [x] 6.2 编写 `README.md` 学习笔记（EIP-191 前缀的作用、r/s/v 含义、为何恢复而不是验证、低 s 与签名延展性、nonce 防重放、动手试试），根 `README.md` 学习路线与目录结构加入练习 2；验证：笔记与 README 中的命令按原样运行成功，所有相对链接指向存在的文件

## 7. 集成检查

- [x] 7.1 运行 `cargo test`、`cargo clippy --all-targets -- -D warnings`、`cargo fmt --check`；验证：全部通过（练习 0、1 的测试数不变，练习 2 的测试全部通过），无警告
- [x] 7.2 检查注释规范与私钥：每个 `.rs` 以 `//!` 开头、每个 `#[test]` 上方有 `///` 注释；`git grep --untracked -nE "[0-9a-fA-F]{64}"` 只包含公开测试私钥、曲线阶与已知哈希/签名

## Workflow follow-up

- `/openspec-verify-change` 核对
- 用户确认后提交推送，再 `/openspec-archive-change` 归档，把 `eth-signature` 合入 `openspec/specs/`
