use std::collections::VecDeque;

const BATCH_SIZE: usize = 25;
pub enum EmbeddingRequest {
    OneToOne,
}

pub struct Queue {
    requests: VecDeque<EmbeddingRequest>,
    batch_size: usize,
}

impl Queue {
    pub fn new() -> Self {
        Queue {
            requests: VecDeque::new(),
            batch_size: BATCH_SIZE,
        }
    }
    pub fn push(&mut self, value: EmbeddingRequest) {
        self.requests.push_back(value);
    }
    pub fn next_batch(&mut self) -> Option<Vec<EmbeddingRequest>> {
        if self.requests.is_empty() {
            return None;
        }
        let count = self.batch_size.min(self.requests.len());
        Some(self.requests.drain(..count).collect())
    }
}
