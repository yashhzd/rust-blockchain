use crate::block::Block;
use crate::pow::ProofOfWork;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;

/// The main blockchain data structure.
///
/// Manages a chain of blocks with proof-of-work consensus.
#[derive(Debug, Serialize, Deserialize)]
pub struct Blockchain {
    chain: Vec<Block>,
    difficulty: usize,
}

impl Blockchain {
    /// Creates a new blockchain with the given mining difficulty.
    ///
    /// Initializes with a genesis block.
    pub fn new(difficulty: usize) -> Self {
        let genesis = Block::genesis();
        log::info!("Blockchain created with difficulty {}", difficulty);
        Blockchain {
            chain: vec![genesis],
            difficulty,
        }
    }

    /// Adds a new block to the chain by mining it.
    ///
    /// Returns a reference to the newly added block.
    pub fn add_block(&mut self, data: String) -> &Block {
        let previous_hash = self.chain.last().unwrap().hash.clone();
        let index = self.chain.len() as u64;
        let pow = ProofOfWork::new(self.difficulty);
        let block = pow.mine(index, &data, &previous_hash);

        log::info!("Block #{} added to chain", block.index);
        self.chain.push(block);
        self.chain.last().unwrap()
    }

    /// Validates the entire blockchain.
    ///
    /// Checks that:
    /// - Each block's hash is correctly computed
    /// - Each block references the previous block's hash
    /// - All blocks meet the proof-of-work difficulty
    pub fn is_valid(&self) -> bool {
        let pow = ProofOfWork::new(self.difficulty);

        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            // Verify hash integrity
            if !current.verify_hash() {
                log::error!("Block #{}: hash verification failed", current.index);
                return false;
            }

            // Verify chain linkage
            if current.previous_hash != previous.hash {
                log::error!("Block #{}: previous hash mismatch", current.index);
                return false;
            }

            // Verify proof of work
            if !pow.validate(current) {
                log::error!("Block #{}: proof of work invalid", current.index);
                return false;
            }
        }

        true
    }

    /// Returns the number of blocks in the chain.
    pub fn len(&self) -> usize {
        self.chain.len()
    }

    /// Returns true if the chain only has the genesis block.
    pub fn is_empty(&self) -> bool {
        self.chain.len() <= 1
    }

    /// Returns an iterator over the blocks.
    pub fn blocks(&self) -> &[Block] {
        &self.chain
    }

    /// Returns the latest block in the chain.
    pub fn latest_block(&self) -> &Block {
        self.chain.last().unwrap()
    }

    /// Saves the blockchain to a JSON file.
    pub fn save_to_file(&self, path: &str) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        fs::write(path, json)
    }

    /// Loads a blockchain from a JSON file.
    pub fn load_from_file(path: &str) -> io::Result<Self> {
        let json = fs::read_to_string(path)?;
        serde_json::from_str(&json).map_err(|e| io::Error::new(io::ErrorKind::Other, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_blockchain_with_genesis_block() {
        let chain = Blockchain::new(1);
        assert_eq!(chain.len(), 1);
        assert_eq!(chain.blocks()[0].index, 0);
    }

    #[test]
    fn should_add_blocks_with_correct_linkage() {
        let mut chain = Blockchain::new(1);
        chain.add_block("Block 1".to_string());
        chain.add_block("Block 2".to_string());

        assert_eq!(chain.len(), 3);
        assert_eq!(chain.blocks()[1].previous_hash, chain.blocks()[0].hash);
        assert_eq!(chain.blocks()[2].previous_hash, chain.blocks()[1].hash);
    }

    #[test]
    fn should_validate_intact_chain() {
        let mut chain = Blockchain::new(1);
        chain.add_block("Block 1".to_string());
        chain.add_block("Block 2".to_string());
        assert!(chain.is_valid());
    }

    #[test]
    fn should_detect_tampered_block_data() {
        let mut chain = Blockchain::new(1);
        chain.add_block("Block 1".to_string());
        chain.chain[1].data = "Tampered".to_string();
        assert!(!chain.is_valid());
    }

    #[test]
    fn should_detect_broken_chain_linkage() {
        let mut chain = Blockchain::new(1);
        chain.add_block("Block 1".to_string());
        chain.add_block("Block 2".to_string());
        chain.chain[1].previous_hash = "fake_hash".to_string();
        assert!(!chain.is_valid());
    }

    #[test]
    fn should_report_non_empty_when_blocks_added() {
        let mut chain = Blockchain::new(1);
        assert!(chain.is_empty());
        chain.add_block("data".to_string());
        assert!(!chain.is_empty());
    }
}
