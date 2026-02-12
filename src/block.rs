use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Represents a single block in the blockchain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: String,
    pub data: String,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
}

impl Block {
    /// Creates a new block with the given parameters.
    /// The hash is computed automatically.
    pub fn new(index: u64, data: String, previous_hash: String, nonce: u64) -> Self {
        let timestamp = Utc::now().to_rfc3339();
        let hash = Self::calculate_hash(index, &timestamp, &data, &previous_hash, nonce);

        Block {
            index,
            timestamp,
            data,
            previous_hash,
            hash,
            nonce,
        }
    }

    /// Creates the genesis (first) block of the chain.
    pub fn genesis() -> Self {
        Block::new(0, "Genesis Block".to_string(), "0".repeat(64), 0)
    }

    /// Calculates the SHA-256 hash of the block's contents.
    pub fn calculate_hash(
        index: u64,
        timestamp: &str,
        data: &str,
        previous_hash: &str,
        nonce: u64,
    ) -> String {
        let input = format!("{}{}{}{}{}", index, timestamp, data, previous_hash, nonce);
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Recalculates and verifies this block's hash.
    pub fn verify_hash(&self) -> bool {
        let calculated = Self::calculate_hash(
            self.index,
            &self.timestamp,
            &self.data,
            &self.previous_hash,
            self.nonce,
        );
        self.hash == calculated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_genesis_block_with_index_zero() {
        let genesis = Block::genesis();
        assert_eq!(genesis.index, 0);
        assert_eq!(genesis.data, "Genesis Block");
        assert_eq!(genesis.previous_hash, "0".repeat(64));
    }

    #[test]
    fn should_produce_valid_hash_on_creation() {
        let block = Block::new(1, "test data".to_string(), "prev_hash".to_string(), 42);
        assert!(block.verify_hash());
    }

    #[test]
    fn should_produce_different_hashes_for_different_data() {
        let block1 = Block::new(1, "data1".to_string(), "prev".to_string(), 0);
        let block2 = Block::new(1, "data2".to_string(), "prev".to_string(), 0);
        assert_ne!(block1.hash, block2.hash);
    }

    #[test]
    fn should_produce_different_hashes_for_different_nonces() {
        let block1 = Block::new(1, "data".to_string(), "prev".to_string(), 0);
        let block2 = Block::new(1, "data".to_string(), "prev".to_string(), 1);
        assert_ne!(block1.hash, block2.hash);
    }

    #[test]
    fn should_detect_tampered_hash() {
        let mut block = Block::new(1, "data".to_string(), "prev".to_string(), 0);
        block.data = "tampered".to_string();
        assert!(!block.verify_hash());
    }
}
