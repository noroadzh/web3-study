//! 阶段 1 练习：带工作量证明（PoW）的迷你区块链。
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

/// 哈希的十六进制形式需以多少个 '0' 开头
const DIFFICULTY: usize = 4;

#[derive(Debug, Clone)]
struct Block {
    index: u64,
    timestamp: u64,
    data: String,
    prev_hash: String,
    nonce: u64,
    hash: String,
}

impl Block {
    fn calc_hash(&self) -> String {
        let input = format!(
            "{}{}{}{}{}",
            self.index, self.timestamp, self.data, self.prev_hash, self.nonce
        );
        hex::encode(Sha256::digest(input.as_bytes()))
    }

    /// 挖矿：不断递增 nonce，直到哈希满足难度
    fn mine(index: u64, data: &str, prev_hash: &str) -> Block {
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
        loop {
            block.hash = block.calc_hash();
            if block.hash.starts_with(&target) {
                return block;
            }
            block.nonce += 1;
        }
    }
}

struct Chain {
    blocks: Vec<Block>,
}

impl Chain {
    fn new() -> Self {
        Chain {
            blocks: vec![Block::mine(0, "genesis", &"0".repeat(64))],
        }
    }

    fn add(&mut self, data: &str) {
        let last = self.blocks.last().unwrap();
        let block = Block::mine(last.index + 1, data, &last.hash);
        self.blocks.push(block);
    }

    /// 校验：每个块的哈希正确、满足难度，且指向上一块
    fn is_valid(&self) -> bool {
        let target = "0".repeat(DIFFICULTY);
        self.blocks.iter().enumerate().all(|(i, b)| {
            b.hash == b.calc_hash()
                && b.hash.starts_with(&target)
                && (i == 0 || b.prev_hash == self.blocks[i - 1].hash)
        })
    }
}

fn main() {
    let mut chain = Chain::new();
    chain.add("Alice -> Bob: 10");
    chain.add("Bob -> Carol: 3");

    for b in &chain.blocks {
        println!(
            "#{} nonce={:<8} hash={} data={}",
            b.index, b.nonce, b.hash, b.data
        );
    }
    println!("链是否有效: {}", chain.is_valid());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_chain_and_tamper_detection() {
        let mut chain = Chain::new();
        chain.add("Alice -> Bob: 10");
        assert!(chain.is_valid());

        // 篡改数据后哈希不再匹配
        chain.blocks[1].data = "Alice -> Bob: 1000".into();
        assert!(!chain.is_valid());
    }
}
