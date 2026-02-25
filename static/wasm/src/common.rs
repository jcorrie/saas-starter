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

pub struct EmbeddingService<T> {
    service_provider: 
}
