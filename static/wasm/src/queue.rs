use crate::state::REQUEST_QUEUE;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Mutex};
use wasm_bindgen::prelude::*;
use web_time::{Duration, Instant};

const BATCH_SIZE: usize = 15;
pub const DEBOUNCE: Duration = Duration::from_millis(75);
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResponse {
    pub id: u64,
    pub result: f32,
}

impl From<EmbeddingResponse> for EmbeddingResponseWasm {
    fn from(val: EmbeddingResponse) -> Self {
        EmbeddingResponseWasm::new(val.id, val.result)
    }
}

#[wasm_bindgen]
pub struct EmbeddingResponseWasm {
    pub id: u64, // Adjust types as needed
    pub result: f32,
}

#[wasm_bindgen]
impl EmbeddingResponseWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(id: u64, result: f32) -> Self {
        Self { id, result }
    }
}

#[derive(Debug, Clone)]
pub struct Queue {
    requests: VecDeque<EmbeddingRequest>,
    pub max_batch_size: usize,
}
impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

impl Queue {
    pub fn new() -> Self {
        Queue {
            requests: VecDeque::new(),
            max_batch_size: BATCH_SIZE,
        }
    }
    pub fn init() -> Result<()> {
        let queue = Arc::new(Mutex::new(Queue::new()));
        match REQUEST_QUEUE.set(queue) {
            Ok(_) => Ok(()),
            Err(_) => Err(anyhow!("Error creating queue")),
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
        let count = self.max_batch_size.min(self.requests.len());
        Some(self.requests.drain(..count).collect())
    }
    pub fn is_flush_required(time_of_last_flush: &Instant) -> bool {
        let elapsed = time_of_last_flush.elapsed();
        if elapsed >= DEBOUNCE { true } else { false }
    }
}
