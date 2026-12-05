# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/06-eth-eip712/`：`Cargo.toml`（含 `[lints] workspace = true`）与带文件头注释的 `src/lib.rs`；验证：`cargo build -p ex06-eth-eip712` 成功

## 2. 哈希（测试先行）

- [x] 2.1 先写失败测试：4 个类型哈希、Ether Mail 域分隔符、Mail 与 Order 结构体哈希、Mail 摘要；再实现 `type_hash`、`Value`、`hash_struct`、`Domain::separator`、`digest`、`Order::struct_hash`，全部带文档注释，注释说明 string 为何要哈希、0x1901 前缀的作用；验证：测试通过，`cargo clippy -p ex06-eth-eip712 --all-targets -- -D warnings` 无警告，人工检查测试注释

## 3. 签名与恢复（测试先行）

- [x] 3.1 先写失败测试：Mail 规范签名与恢复、订单签名、篡改金额与换链、非法签名；再实现 `sign_digest`、`recover_digest`、`Eip712Error`；验证：测试通过，clippy 无警告，人工检查测试注释

## 4. 演示与笔记

- [x] 4.1 编写 `examples/demo.rs`（完整注释）模拟商城下单签名与服务器验证；`README.md` 学习笔记；根 `README.md` 加入练习 6；验证：`cargo run -p ex06-eth-eip712 --example demo` 显示验证通过与篡改失败、不打印私钥，链接有效

## 5. 集成检查

- [x] 5.1 `cargo test`、clippy、fmt 全部通过；文件头与测试注释合规；十六进制串只含公开数据

## Workflow follow-up

- 核对 → 提交推送 → 归档并同步 `eth-eip712` 主规格
