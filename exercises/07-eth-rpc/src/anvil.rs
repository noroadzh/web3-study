//! # 本地测试节点（Anvil）
//!
//! 测试需要一条"干净、可控、不花钱"的链。Anvil（Foundry 工具集的一部分）在本机模拟以太坊节点：
//! 链 ID 31337，预置 10 个与 Hardhat 相同的测试账户，每个 10000 ETH，交易立即出块。
//!
//! [`TestNode::start`] 在空闲端口启动一个全新的 Anvil，句柄被释放（离开作用域）时自动关闭进程，
//! 所以每个测试都有独立的链，互不干扰。练习 8、9 的测试也使用它。
//!
//! 安装 Anvil：`curl -L https://foundry.paradigm.xyz | bash && ~/.foundry/bin/foundryup`

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

/// 一个正在运行的 Anvil 节点。
pub struct TestNode {
    /// Anvil 子进程，释放时终止。
    child: std::process::Child,
    /// 节点地址，如 `http://127.0.0.1:41234`。
    url: String,
}

impl TestNode {
    /// 在空闲端口启动 Anvil，等它能响应请求后返回。
    ///
    /// 找不到 anvil 或 10 秒内没有就绪时 panic（测试应失败而不是被跳过）。
    pub fn start() -> TestNode {
        // 让操作系统分配一个空闲端口，拿到端口号后立即释放，再交给 Anvil 使用
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())
            .expect("无法取得空闲端口")
            .port();
        let bin = anvil_path().unwrap_or_else(|| {
            panic!("找不到 anvil。请安装 Foundry：curl -L https://foundry.paradigm.xyz | bash && ~/.foundry/bin/foundryup")
        });
        let child = Command::new(bin)
            .args(["--port", &port.to_string(), "--silent"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("启动 anvil 失败");
        // 先构造句柄再等待：如果等待超时而 panic，句柄被释放时也会终止子进程，不会残留
        let node = TestNode {
            child,
            url: format!("http://127.0.0.1:{port}"),
        };
        let client = crate::Client::new(&node.url);
        for _ in 0..100 {
            if client.chain_id().is_ok() {
                return node;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("anvil 在 10 秒内没有就绪");
    }

    /// 节点的 HTTP 地址，传给 [`crate::Client::new`]。
    pub fn url(&self) -> &str {
        &self.url
    }
}

impl Drop for TestNode {
    /// 释放时终止 Anvil 进程并回收，避免测试结束后残留后台进程。
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 查找 anvil：环境变量 `ANVIL_BIN` → PATH 中的 `anvil` → `~/.foundry/bin/anvil`（foundryup 的默认位置）。
fn anvil_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ANVIL_BIN") {
        return Some(path.into());
    }
    let in_path = std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join("anvil"))
            .find(|candidate| candidate.is_file())
    });
    in_path.or_else(|| {
        let candidate = PathBuf::from(std::env::var_os("HOME")?).join(".foundry/bin/anvil");
        candidate.is_file().then_some(candidate)
    })
}
