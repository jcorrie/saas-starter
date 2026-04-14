use std::sync::{Arc, Mutex};
use wasm_bindgen::prelude::*;
pub mod common;
pub mod queue;
mod regex_example;
mod state;
use regex_example::extract;
use web_sys::console;
pub mod burn_wrapper;
pub mod candle_wrapper;
use crate::burn_wrapper::BurnEmbeddingProvider;
use crate::common::EmbeddingService;
use crate::queue::{EmbeddingRequest, EmbeddingResponse, EmbeddingResponseWasm, Queue};
use serde_wasm_bindgen::to_value;
pub use state::{BURN_EMBEDDING_PROVIDER, REQUEST_QUEUE, TIME_OF_LAST_FLUSH};
use web_time::{Duration, Instant};

#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello {} from Wasm!", name)
}

#[wasm_bindgen]
pub fn regex_extract(pattern: &str, text: &str) -> JsValue {
    combi_log!("this is a test");
    let result = extract(pattern, text);
    to_value(&result).unwrap()
}
/// Initialize the model — async because WebGPU device setup is async.
/// Call `await init_model()` from JS before using similarity_one_to_one.
#[wasm_bindgen]
pub async fn init_model() {
    combi_log!("Starting to load model");
    match BurnEmbeddingProvider::init_async().await {
        Ok(()) => combi_log!("Model initialised."),
        Err(e) => combi_log!("Error loading embedding provider: {}", e),
    }
    match Queue::init() {
        Ok(()) => combi_log!("Queue initialised"),
        Err(e) => combi_log!("Error initialising queue: {}", e),
    }
}
#[wasm_bindgen]
pub async fn similarity_one_to_one(text1: &str, text2: &str) -> f32 {
    console::log_1(&"Starting".into());
    let provider = BURN_EMBEDDING_PROVIDER.get().expect("Can't read provider");
    console::log_1(&"Loaded provider".into());
    let similarity: f32 = provider
        .similarity_one_to_one(text1, text2)
        .await
        .expect("Error  retrieving similarity");
    console::log_1(&similarity.into());
    similarity
}

#[wasm_bindgen]
pub async fn similarity_one_to_one_queue(
    request_id: u64,
    text1: &str,
    text2: &str,
) -> Result<Vec<EmbeddingResponseWasm>, JsValue> {
    combi_log!("Received rquest");
    let request = EmbeddingRequest {
        id: request_id,
        text1: text1.to_string(),
        text2: text2.to_string(),
    };
    let provider = BURN_EMBEDDING_PROVIDER.get().expect("Can't read provider");
    REQUEST_QUEUE.get().unwrap().lock().unwrap().push(request);
    let current_batch_size = REQUEST_QUEUE
        .get()
        .unwrap()
        .lock()
        .unwrap()
        .current_batch_size();
    if current_batch_size >= REQUEST_QUEUE.get().unwrap().lock().unwrap().max_batch_size {
        let requests = REQUEST_QUEUE
            .get()
            .unwrap()
            .lock()
            .unwrap()
            .next_batch()
            .unwrap();
        let results = provider
            .similarity_batch(requests)
            .await
            .expect("Failure reading batch");
        let relevant_result: Vec<EmbeddingResponse> =
            results.into_iter().collect::<Vec<EmbeddingResponse>>();
        let arc: Arc<Mutex<Instant>> = TIME_OF_LAST_FLUSH.clone();
        let mut guard = arc.lock().expect("mutex poisoned");
        *guard = Instant::now();

        Ok(relevant_result.into_iter().map(|x| x.into()).collect())
    } else {
        let flush_is_required = {
            let time_of_last_flush = TIME_OF_LAST_FLUSH.lock().unwrap();
            let flush_is_required = Queue::is_flush_required(&*time_of_last_flush);
            flush_is_required
        };
        if flush_is_required {
            let requests = REQUEST_QUEUE
                .get()
                .unwrap()
                .lock()
                .unwrap()
                .next_batch()
                .unwrap();
            let results = provider
                .similarity_batch(requests)
                .await
                .expect("Failure reading batch");
            let relevant_result: Vec<EmbeddingResponse> =
                results.into_iter().collect::<Vec<EmbeddingResponse>>();
            let arc: Arc<Mutex<Instant>> = TIME_OF_LAST_FLUSH.clone();
            let mut guard = arc.lock().expect("mutex poisoned");
            *guard = Instant::now();
            return Ok(relevant_result.into_iter().map(|x| x.into()).collect());
        }
        Ok(Vec::new())
    }
}

#[wasm_bindgen]
pub async fn similarity_lookup(
    request_id: u64,
    lookup_value: &str,
    lookup_array: Vec<String>,
) -> Result<EmbeddingResponseWasm, JsValue> {
    combi_log!("Received rquest");
    let provider = BURN_EMBEDDING_PROVIDER.get().expect("Can't read provider");
    let lookup_array: Vec<&str> = lookup_array.iter().map(|s| s.as_str()).collect();
    let result = provider
        .similarity_lookup(lookup_value, lookup_array)
        .await
        .expect("Failure reading batch") as f32;

    let wasm_result: EmbeddingResponseWasm = EmbeddingResponseWasm::new(request_id, result);
    Ok(wasm_result)
}
