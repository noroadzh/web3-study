# Tasks

## 1. 练习文件夹

- [x] 1.1 创建 `exercises/04-eth-abi/`：`Cargo.toml`（含 `[lints] workspace = true`）与带文件头注释的 `src/lib.rs`；验证：`cargo build -p ex04-eth-abi` 成功

## 2. 选择器与编码（测试先行）

- [x] 2.1 先写失败测试：7 个选择器、transfer/balanceOf 调用数据、u128 最大值、3 个单 string、混合、两个 string；再实现 `Token`、`selector`、`encode`、`encode_call`，全部带文档注释，关键步骤注释头尾结构与偏移计算；验证：测试通过，`cargo clippy -p ex04-eth-abi --all-targets -- -D warnings` 无警告，人工检查测试注释

## 3. 解码（测试先行）

- [x] 3.1 先写失败测试：所有编码结果往返一致、6 类非法数据报错；再实现 `ParamType`、`AbiError`、`decode`，每个校验注释原因；验证：测试通过，clippy 无警告，人工检查测试注释
- [x] 3.2 先写失败测试：解析 transfer 调用、选择器不匹配；再实现 `decode_call`；验证：测试通过，clippy 无警告，人工检查测试注释

## 4. 演示与笔记

- [x] 4.1 编写 `examples/demo.rs`（完整注释）逐 32 字节拆解 transfer 调用数据与 `symbol()` 返回值；`README.md` 学习笔记；根 `README.md` 学习路线、目录结构、运行命令加入练习 4；验证：`cargo run -p ex04-eth-abi --example demo` 正常输出，链接有效

## 5. 集成检查

- [x] 5.1 `cargo test`、clippy、fmt 全部通过；文件头与测试注释合规；十六进制串只含公开数据

## Workflow follow-up

- 核对 → 提交推送 → 归档并同步 `eth-abi` 主规格
