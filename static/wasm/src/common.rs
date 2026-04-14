use crate::queue::{EmbeddingRequest, EmbeddingResponse};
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
    async fn similarity_one_to_one(&self, text1: &str, text2: &str) -> Result<f32>;
    async fn similarity_batch(
        &self,
        requests: Vec<EmbeddingRequest>,
    ) -> Result<Vec<EmbeddingResponse>>;
    async fn similarity_lookup(&self, lookup_value: &str, lookup_array: Vec<&str>) -> Result<u32>;
}

#[cfg(target_arch = "wasm32")]
#[macro_export]
macro_rules! combi_log {
    ($($arg:tt)*) => {
        web_sys::console::log_1(&format!($($arg)*).into())
    };
}

#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! combi_log {
    ($($arg:tt)*) => {
        println!($($arg)*)
    };
}
