use anyhow::Result;
use std::sync::Arc;

enum EmbeddingServiceProviders {
    Burn,
    Candle,
}

pub trait SharedResource<T> {
    fn init_resource(&self) -> Result<()>;
    fn get_resource(&self) -> Result<Arc<T>>;
    fn is_initialised(&self) -> bool;
}

pub trait EmbeddingService: Sized {
    fn similarity_one_to_one(&self, text1: &str, text2: &str) -> Result<f32>;
}
