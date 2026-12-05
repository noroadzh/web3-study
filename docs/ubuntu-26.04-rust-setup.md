# Ubuntu 26.04.1 LTS 搭建 Rust 开发环境

> 记录于 2026-12-05，环境为 Hyper-V 虚拟机。标注 ✅ 的步骤已在这台机器上实际执行并验证；标注 ⬜ 的是推荐但尚未安装的步骤。

## 0. 已验证的环境

| 项目 | 版本 |
|------|------|
| 系统 | Ubuntu 26.04.1 LTS (Resolute Raccoon)，内核 7.0.0-44-generic |
| rustup | 1.29.3 |
| rustc / cargo | 1.100.0（stable-x86_64-unknown-linux-gnu） |
| gcc | 15.2.0（build-essential 12.12ubuntu2.26.04.2） |
| git / curl | 2.53.0 / 8.18.0 |

## 1. 系统依赖 ✅

```bash
sudo apt update
sudo apt install -y build-essential curl git
```

- `build-essential` 提供 `cc` 链接器。**不装会报错 `error: linker 'cc' not found`**，很多 crate 的 build script（例如 `generic-array`）都会编译失败。

## 2. 安装 Rust（rustup）✅

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# 选择 1) 默认安装
source "$HOME/.cargo/env"
rustup default stable
```

安装程序会把 `. "$HOME/.cargo/env"` 写入 `~/.profile` 和 `~/.bashrc`，新开的终端会自动生效。

> 注意：通过 `ssh host '命令'` 执行非交互命令时不会加载 `~/.bashrc`，需要先 `source ~/.cargo/env`，或使用绝对路径 `~/.cargo/bin/cargo`。

### 国内网络加速（可选）

```bash
# 安装 rustup 前设置
export RUSTUP_DIST_SERVER=https://rsproxy.cn
export RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup
curl --proto '=https' --tlsv1.2 -sSf https://rsproxy.cn/rustup-init.sh | sh
```

crates.io 镜像，写入 `~/.cargo/config.toml`。✅ **本虚拟机实际使用的是中科大（ustc）镜像：**

```toml
[source.crates-io]
replace-with = "ustc"

[source.ustc]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
```

> 配置镜像后，`cargo search` / `cargo info` 会报错 `crates-io is replaced with non-remote-registry source`，需加 `--registry crates-io` 直接查询官方源。

或者使用 rsproxy 镜像：

```toml
[source.crates-io]
replace-with = "rsproxy-sparse"

[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
```

## 3. 常用组件 ⬜

```bash
rustup component add clippy rustfmt rust-analyzer rust-src
```

> 目前 `~/.cargo/bin` 下已有 `cargo-clippy`、`rustfmt` 等代理命令，但对应组件还没安装，首次运行时才会下载（或报错）。用 `rustup component list --installed` 查看已安装的组件。

## 4. Web3 开发常用系统库 ⬜

```bash
sudo apt install -y pkg-config libssl-dev clang
```

- `pkg-config` + `libssl-dev`：`openssl-sys`、启用 native-tls 的 `reqwest` 等 crate 需要
- `clang`：部分密码学库、Solana / Substrate 工具链需要

后续阶段可按需安装：

```bash
# Foundry（本地测试链 anvil；练习 7–9 的测试需要）✅ 已安装 1.10.1（~/.foundry/bin）
curl -L https://foundry.paradigm.xyz | bash && ~/.foundry/bin/foundryup

# Solana CLI + Anchor（以官方文档为准）
# https://solana.com/docs/intro/installation
```

## 5. 验证 ✅

```bash
cd ~/code/rust/web3
cargo test          # 期望：1 passed
cargo run --release # 期望：输出 3 个区块，最后一行"链是否有效: true"
```

## 6. 从 Windows 宿主机访问

- 虚拟机接在 Hyper-V 的 Default Switch 上，IP **重启后可能变化**。在宿主机的 PowerShell（管理员）中查询：
  ```powershell
  Get-VMNetworkAdapter -VMName 'Ubuntu-26.04.1' | Select MacAddress   # 得到 MAC
  arp -a | findstr 00-15-5d-00-64-06                                   # 用 MAC 找 IP
  ```
- SSH 登录：`ssh noroadzh@<IP>`（宿主机已配置密钥免密登录）
- 编辑代码：VS Code 安装 Remote-SSH 插件，连接 `noroadzh@<IP>`，打开 `/home/noroadzh/code/rust/web3`

## 7. 日常维护

```bash
rustup update         # 升级工具链
cargo clean           # 清理 target/ 释放磁盘空间
```

## 已知问题

- `~/.bashrc` 第 121 行和第 124 行都写了 `. "$HOME/.cargo/env"`，重复加载不影响使用，可以删掉其中一行。
