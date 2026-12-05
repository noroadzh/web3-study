# 练习独立文件夹 + 注释规范 —— 设计

## 背景与目的

用户要求：每个练习必须单独一个文件夹存放；代码必须有注释。
现状：练习 1 分散在 `src/eth/address.rs`、`examples/01_address.rs`、`docs/learn/01-address.md` 三处；迷你链在 `src/main.rs`。注释稀少（`src/main.rs` 108 行仅 5 行注释，`src/eth/address.rs` 169 行仅 11 行），类型、字段、测试几乎没有说明。

## 目标

- 一个练习 = 一个文件夹，代码、测试、演示、笔记全部在内
- 现有两个练习按注释规范补全注释
- 规范写进 `CLAUDE.md` 和 `openspec/config.yaml`，后续练习自动遵守，并尽量由工具强制检查

## 非目标

- 不改变任何功能和测试断言（测试数量和结果保持不变：10 + 1）
- 不修改已归档的 OpenSpec 变更（它们是历史记录，保留旧路径）

## 方案对比（用户已选 A）

| 方案 | 说明 | 结论 |
|------|------|------|
| A. Cargo workspace，每个练习一个 crate | `exercises/NN-名称/` 各自有 `Cargo.toml`、`src/`、`examples/`、`README.md` | **采用**：真正"一个文件夹 = 一个练习"，可单独运行，也能一次测试全部；后续练习通过 path 依赖复用前面的练习 |
| B. 单 crate，`src/` 下按练习分文件夹 | 改动小 | 放弃：演示程序受 `examples/` 目录约定限制，笔记放进 `src/` 不自然，做不到一个文件夹装下整个练习 |

## 设计

### 目录结构

```
Cargo.toml                    workspace 根：members = ["exercises/*"]，统一 lints
exercises/
  00-mini-chain/              package ex00-mini-chain（二进制）
    Cargo.toml  src/main.rs  README.md
  01-eth-address/             package ex01-eth-address（库 + 演示）
    Cargo.toml  src/lib.rs  examples/demo.rs  README.md
```

- 练习 1 的代码从 `src/eth/address.rs` 平移到 `exercises/01-eth-address/src/lib.rs`（去掉 `eth::address` 模块层级），演示改名为 `examples/demo.rs`，笔记移为该文件夹的 `README.md`（GitHub 打开文件夹即显示）
- 迷你链新增一份简短笔记 `exercises/00-mini-chain/README.md`
- 删除根目录的 `src/`、`examples/`、`docs/learn/`
- 命名规则：文件夹 `NN-kebab-名称`，package `exNN-kebab-名称`
- 运行方式：`cargo test`（全部）、`cargo test -p ex01-eth-address`、`cargo run -p ex01-eth-address --example demo`、`cargo run -p ex00-mini-chain`

### 注释规范（用户已确认）

1. 每个文件开头：说明本练习学什么、怎么运行
2. 每个类型、字段、函数都有文档注释（`///`），写清输入、输出和出错情况
3. 关键步骤加行内注释，重点写"为什么"
4. 每个测试写明验证的是哪条规则、测试数据来自哪里

### 用工具强制检查（我的判断）

在 workspace 根 `Cargo.toml` 配置统一 lints，各练习 `[lints] workspace = true` 继承：
- `rust.missing_docs = "warn"`：公开项必须有文档注释
- `clippy.missing_docs_in_private_items = "warn"`：私有项（含字段、测试函数）也必须有文档注释

配合 `cargo clippy --all-targets -- -D warnings`，规范 2 中"有没有注释"可以机器检查；规范 1、3、4（测试代码不在 lint 检查范围内，实施时实测确认）和注释质量仍需人工检查。

### 规范落地

- `CLAUDE.md` 新增"练习组织"和"注释规范"两节
- `openspec/config.yaml` 增加 `rules`，让以后每个练习的 design/tasks 都包含独立文件夹和注释要求
- 根 `README.md` 更新目录结构、运行命令和学习路线中的链接
