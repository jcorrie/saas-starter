use std::collections::VecDeque;

const BATCH_SIZE: usize = 3;

/// A single embedding request carrying the data needed for inference.
#[derive(Debug, Clone)]
pub struct EmbeddingRequest {
    /// Unique identifier so the caller can match responses back to requests.
    pub id: u64,
    /// The kind of work to perform.
    pub kind: EmbeddingRequestKind,
}

#[derive(Debug, Clone)]
pub enum EmbeddingRequestKind {
    /// Compare two sentences and return a similarity score.
    OneToOne { text1: String, text2: String },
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

    /// Push a slice of requests in one go.
    pub fn push_many(&mut self, values: impl IntoIterator<Item = EmbeddingRequest>) {
        self.requests.extend(values);
    }

    pub fn len(&self) -> usize {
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
