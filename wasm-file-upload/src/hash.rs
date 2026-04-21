use sha2::{Sha256, Digest};

pub struct HashCalculator {
    hasher: Sha256,
}

impl HashCalculator {
    pub fn new() -> Self {
        Self {
            hasher: Sha256::new(),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    pub fn finalize(self) -> String {
        format!("{:x}", self.hasher.finalize())
    }
}

impl Default for HashCalculator {
    fn default() -> Self {
        Self::new()
    }
}
