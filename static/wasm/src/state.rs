use crate::Queue;
use crate::burn_wrapper::{BurnEmbeddingProvider, EmbeddingModel, EmbeddingTokenizer};
use std::sync::{Arc, Mutex, OnceLock};
pub static REQUEST_QUEUE: OnceLock<Arc<Mutex<Queue>>> = OnceLock::new();
// pub static TIME_SINCE_LAST_FLUSH
pub static BURN_MODEL: EmbeddingModel = OnceLock::new();
pub static BURN_TOKENIZER: EmbeddingTokenizer = OnceLock::new();
pub static BURN_EMBEDDING_PROVIDER: OnceLock<BurnEmbeddingProvider> = OnceLock::new();
