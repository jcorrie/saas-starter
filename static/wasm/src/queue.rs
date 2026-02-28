use std::collections::VecDeque;
use std::fmt;

const BATCH_SIZE: usize = 3;

/// A single embedding request carrying the data needed for inference.
#[derive(Debug, Clone)]
pub struct EmbeddingRequest {
    /// Unique identifier so the caller can match responses back to requests.
    pub id: u64,
    /// The kind of work to perform.
    pub text1: String,
    pub text2: String,
} // Implement `Display` for `MinMax`.
impl fmt::Display for EmbeddingRequest {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Use `self.number` to refer to each positional data point.
        write!(f, "({}, {})", self.text1, self.text2)
    }
}

/// Result of a completed embedding request.
#[derive(Debug, Clone)]
pub struct EmbeddingResponse {
    pub id: u64,
    pub result: EmbeddingResult,
}

#[derive(Debug, Clone)]
pub enum EmbeddingResult {
    Similarity(f32),
    Error(String),
}

pub struct Queue {
    requests: VecDeque<EmbeddingRequest>,
    pub batch_size: usize,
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

    /// Push a slice of requests in one go.
    pub fn push_many(&mut self, values: impl IntoIterator<Item = EmbeddingRequest>) {
        self.requests.extend(values);
    }

    pub fn current_batch_size(&self) -> usize {
        self.requests.len()
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    pub fn next_batch(&mut self) -> Option<Vec<EmbeddingRequest>> {
        if self.requests.is_empty() {
            return None;
        }
        let count = self.batch_size.min(self.requests.len());
        Some(self.requests.drain(..count).collect())
    }
}
