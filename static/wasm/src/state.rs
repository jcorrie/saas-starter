use crate::Queue;
use crate::burn_wrapper::{BurnEmbeddingProvider, EmbeddingModel, EmbeddingTokenizer};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use web_time::{Duration, Instant};
pub static REQUEST_QUEUE: OnceLock<Arc<Mutex<Queue>>> = OnceLock::new();

pub static TIME_OF_LAST_FLUSH: LazyLock<Arc<Mutex<Instant>>> =
    LazyLock::new(|| Arc::new(Mutex::new(Instant::now())));
pub static BURN_MODEL: EmbeddingModel = OnceLock::new();
pub static BURN_TOKENIZER: EmbeddingTokenizer = OnceLock::new();
pub static BURN_EMBEDDING_PROVIDER: OnceLock<BurnEmbeddingProvider> = OnceLock::new();
