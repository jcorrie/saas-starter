use wasm_bindgen::prelude::*;
pub mod common;
mod regex_example;
use regex_example::extract;
use web_sys::console;
pub mod burn;
pub mod candle_embed;
use crate::burn::{BURN_EMBEDDING_PROVIDER, BurnEmbeddingProvider};
use crate::common::{EmbeddingService, SharedResource};
use serde_wasm_bindgen::to_value;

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
    let result = extract(pattern, text);
    to_value(&result).unwrap()
}
#[wasm_bindgen(start)]
pub fn loan_model() {
    combi_log!("Starting to load model");
    let model_load = BurnEmbeddingProvider::init();
    if model_load.is_err() {
        combi_log!("Error loading embeding provider");
    } else {
        combi_log!("Model initialised.");
    }
}
#[wasm_bindgen]
pub fn similarity_one_to_one(text1: &str, text2: &str) -> f32 {
    console::log_1(&"Starting".into());
    let provider = burn::BURN_EMBEDDING_PROVIDER
        .get()
        .expect("Can't read provider");
    console::log_1(&"Loaded provider".into());
    let similarity = provider
        .similarity_one_to_one(text1, text2)
        .expect("Error  retrieving similarity");
    console::log_1(&similarity.into());
    similarity
}
