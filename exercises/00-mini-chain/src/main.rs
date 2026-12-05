//! # 练习 0：带工作量证明（PoW）的迷你区块链
//!
//! 学什么：区块链最核心的三个概念——
//! 1. **区块**用哈希串起来：每个区块记录上一个区块的哈希，形成"链"；
//! 2. **工作量证明**：必须反复尝试才能找到满足难度的哈希，伪造历史的成本极高；
//! 3. **防篡改**：改动任意一个区块的数据，它的哈希就会变化，整条链校验失败。
//!
//! 运行：`cargo run -p ex00-mini-chain`
//! 测试：`cargo test -p ex00-mini-chain`

use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

/// 挖矿难度：区块哈希的十六进制形式必须以多少个 '0' 开头。
///
/// 每多一个 '0'，平均需要的尝试次数就乘以 16（一个十六进制位有 16 种取值），
/// 4 个 '0' 平均约需 16⁴ = 65536 次尝试，在普通电脑上不到一秒。
const DIFFICULTY: usize = 4;

/// 一个区块：链上的一条记录。
#[derive(Debug, Clone)]
struct Block {
    /// 区块高度：创世区块为 0，之后每个区块加 1。
    index: u64,
    /// 出块时间（Unix 时间戳，秒）。
    timestamp: u64,
    /// 区块承载的数据，这里用一段文字模拟交易。
    data: String,
    /// 上一个区块的哈希——正是这个字段把区块"链"在一起。
    prev_hash: String,
    /// 挖矿时不断调整的计数器，用来改变哈希结果直到满足难度。
    nonce: u64,
    /// 本区块的哈希（SHA-256，十六进制字符串），由其余所有字段计算得出。
    hash: String,
}

impl Block {
    /// 根据区块的全部内容（除 `hash` 自身外）计算 SHA-256 哈希。
    ///
    /// 返回 64 个字符的十六进制字符串。任何字段哪怕改动一个字符，结果都会完全不同。
    fn calc_hash(&self) -> String {
        // 把所有字段拼成一个字符串作为哈希输入；包含 prev_hash，
        // 所以修改前面的区块会连带使后面所有区块的 prev_hash 对不上
        let input = format!(
            "{}{}{}{}{}",
            self.index, self.timestamp, self.data, self.prev_hash, self.nonce
        );
        hex::encode(Sha256::digest(input.as_bytes()))
    }

    /// 挖矿：创建一个新区块，并不断递增 `nonce`，直到哈希满足难度要求。
    ///
    /// - `index`：新区块的高度
    /// - `data`：区块数据
    /// - `prev_hash`：上一个区块的哈希
    ///
    /// 返回已经挖好（哈希满足难度）的区块。
    fn mine(index: u64, data: &str, prev_hash: &str) -> Block {
        // unwrap：系统时间早于 1970 年才会失败，学习示例中可以忽略
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut block = Block {
            index,
            timestamp,
            data: data.to_string(),
            prev_hash: prev_hash.to_string(),
            nonce: 0,
            hash: String::new(),
        };
        let target = "0".repeat(DIFFICULTY);
        // 哈希无法预测，只能逐个尝试 nonce——这就是"工作量"
        loop {
            block.hash = block.calc_hash();
            if block.hash.starts_with(&target) {
                return block;
            }
            block.nonce += 1;
        }
    }
}

/// 区块链：按顺序排列的区块列表。
struct Chain {
    /// 全部区块，下标与区块高度 `index` 一致，第 0 个是创世区块。
    blocks: Vec<Block>,
}

impl Chain {
    /// 创建一条只包含创世区块的新链。
    ///
    /// 创世区块没有上一个区块，`prev_hash` 约定为 64 个 '0'。
    fn new() -> Self {
        Chain {
            blocks: vec![Block::mine(0, "genesis", &"0".repeat(64))],
        }
    }

    /// 挖出一个包含 `data` 的新区块，并追加到链尾。
    fn add(&mut self, data: &str) {
        // unwrap：链至少包含创世区块，永远不为空
        let last = self.blocks.last().unwrap();
        // 新区块记录链尾区块的哈希，从而接到链上
        let block = Block::mine(last.index + 1, data, &last.hash);
        self.blocks.push(block);
    }

    /// 校验整条链是否有效，有效返回 `true`。
    ///
    /// 每个区块必须同时满足三个条件：
    /// 1. 存储的哈希等于重新计算的哈希（数据没被改过）；
    /// 2. 哈希满足难度（确实做过工作量证明）；
    /// 3. `prev_hash` 等于上一个区块的哈希（链没有断开），创世区块除外。
    fn is_valid(&self) -> bool {
        let target = "0".repeat(DIFFICULTY);
        self.blocks.iter().enumerate().all(|(i, b)| {
            b.hash == b.calc_hash()
                && b.hash.starts_with(&target)
                && (i == 0 || b.prev_hash == self.blocks[i - 1].hash)
        })
    }
}

/// 演示：建链、挖两个区块、打印每个区块并校验整条链。
fn main() {
    let mut chain = Chain::new();
    chain.add("Alice -> Bob: 10");
    chain.add("Bob -> Carol: 3");

    // nonce 越大说明这个区块尝试的次数越多；每个哈希都以 DIFFICULTY 个 0 开头
    for b in &chain.blocks {
        println!(
            "#{} nonce={:<8} hash={} data={}",
            b.index, b.nonce, b.hash, b.data
        );
    }
    println!("链是否有效: {}", chain.is_valid());
}

/// 测试：验证链的有效性校验与防篡改能力。
#[cfg(test)]
mod tests {
    use super::*;

    /// 规则：正常挖出的链校验通过；篡改任一区块的数据后校验失败。
    ///
    /// 数据：自行构造的两笔模拟交易，把第 1 个区块的金额从 10 改为 1000 模拟篡改。
    #[test]
    fn valid_chain_and_tamper_detection() {
        let mut chain = Chain::new();
        chain.add("Alice -> Bob: 10");
        assert!(chain.is_valid());

        // 篡改数据后，该区块存储的 hash 与重新计算的哈希不再一致
        chain.blocks[1].data = "Alice -> Bob: 1000".into();
        assert!(!chain.is_valid());
    }
}
