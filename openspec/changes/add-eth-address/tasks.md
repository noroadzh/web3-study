# Tasks

## 1. 项目结构与依赖

- [x] 1.1 `Cargo.toml` 新增 `k256 = "0.14"`、`sha3 = "0.12"`；新增 `src/lib.rs`（`pub mod eth;`）、`src/eth/mod.rs`（`pub mod address;`）、空的 `src/eth/address.rs`；验证：`cargo build` 成功，且 `cargo test` 中原有迷你链测试仍通过
- [x] 1.2 在 `docs/ubuntu-26.04-rust-setup.md` 记录虚拟机实际使用的 ustc crates.io 镜像配置；验证：文档中的配置与 `~/.cargo/config.toml` 一致

## 2. 私钥与公钥（测试先行）

- [x] 2.1 先写失败测试：全零私钥、等于曲线阶 n 的私钥均返回"无效私钥"错误；再实现错误枚举（`Display` + `std::error::Error`）与私钥校验；验证：`cargo test eth::address` 中这两个测试通过
- [x] 2.2 先写失败测试：公钥为 65 字节且首字节 `0x04`、同一私钥两次推导结果相同；再实现私钥 → 未压缩公钥；验证：相关测试通过

## 3. 地址与 EIP-55（测试先行）

- [x] 3.1 先写失败测试：EIP-55 规范的 6 个示例地址（4 个大小写混排 + 全大写 + 全小写）；再手写 `to_checksum`（哈希输入为小写十六进制字符串的 ASCII）；验证：6 个用例全部通过
- [x] 3.2 先写失败测试：Hardhat 账户 #0 与以太坊文档示例账户两组"私钥 → 地址"；再实现公钥 → 地址（去 `0x04` → `Keccak256` → 取后 20 字节）；验证：两组用例通过，且输出与 spec 中的 EIP-55 地址逐字符一致

## 4. 随机生成

- [x] 4.1 先写失败测试：随机私钥可推出合法的 EIP-55 地址、连续两次生成结果不同；再用 k256 0.14 的安全随机数实现生成函数（API 以 docs.rs 0.14 文档为准）；验证：测试通过

## 5. 演示与学习笔记

- [x] 5.1 编写 `examples/01_address.rs`：用 Hardhat 账户 #0 逐步打印各中间值，再随机生成一个钱包并打印"仅供学习、切勿存入真实资产"警告；验证：`cargo run --example 01_address` 输出的地址为 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`，且包含警告文字
- [x] 5.2 编写 `docs/learn/01-address.md`（每一步的原因、Keccak 与 SHA3 的区别、EIP-55 的作用），并在 README 学习路线中标注练习 1 的入口；验证：笔记中引用的命令能按原样运行，README 链接指向正确文件

## 6. 集成检查

- [x] 6.1 运行 `cargo test`、`cargo clippy --all-targets`、`cargo fmt --check`；验证：全部通过，无警告
- [x] 6.2 确认仓库中没有非公开私钥：`git grep -nE "[0-9a-fA-F]{64}"` 的结果只包含 spec/测试/文档中的公开测试私钥和已知哈希

## Workflow follow-up

- `/openspec-verify-change` 核对实现与 spec 场景一致
- 用户确认后提交推送，再 `/openspec-archive-change` 归档，把 `eth-address` 合入 `openspec/specs/`
