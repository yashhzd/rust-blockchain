use crate::block::Block;

/// Proof of Work consensus mechanism.
///
/// Finds a nonce such that the block's hash starts with
/// a specified number of leading zeros (the difficulty).
pub struct ProofOfWork {
    pub difficulty: usize,
}

impl ProofOfWork {
    pub fn new(difficulty: usize) -> Self {
        ProofOfWork { difficulty }
    }

    /// Returns the target prefix that valid hashes must start with.
    fn target_prefix(&self) -> String {
        "0".repeat(self.difficulty)
    }

    /// Mines a block by finding a valid nonce.
    ///
    /// Increments the nonce until the hash meets the difficulty requirement.
    pub fn mine(&self, index: u64, data: &str, previous_hash: &str) -> Block {
        let prefix = self.target_prefix();
        let timestamp = chrono::Utc::now().to_rfc3339();
        let mut nonce: u64 = 0;

        loop {
            let hash = Block::calculate_hash(index, &timestamp, data, previous_hash, nonce);
            if hash.starts_with(&prefix) {
                log::debug!("Block mined: nonce={}, hash={}", nonce, hash);
                return Block {
                    index,
                    timestamp: timestamp.clone(),
                    data: data.to_string(),
                    previous_hash: previous_hash.to_string(),
                    hash,
                    nonce,
                };
            }
            nonce += 1;
        }
    }

    /// Validates that a block's hash meets the difficulty requirement.
    pub fn validate(&self, block: &Block) -> bool {
        block.hash.starts_with(&self.target_prefix()) && block.verify_hash()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_mine_block_with_valid_hash_prefix() {
        let pow = ProofOfWork::new(2);
        let block = pow.mine(1, "test", "prev_hash");
        assert!(block.hash.starts_with("00"));
    }

    #[test]
    fn should_validate_correctly_mined_block() {
        let pow = ProofOfWork::new(2);
        let block = pow.mine(1, "test", "prev_hash");
        assert!(pow.validate(&block));
    }

    #[test]
    fn should_reject_block_with_wrong_difficulty() {
        let pow_easy = ProofOfWork::new(1);
        let pow_hard = ProofOfWork::new(4);
        let block = pow_easy.mine(1, "test", "prev_hash");
        // An easy block won't necessarily pass hard difficulty
        // (it might by chance, but extremely unlikely with difficulty 4)
        if !block.hash.starts_with("0000") {
            assert!(!pow_hard.validate(&block));
        }
    }
}
