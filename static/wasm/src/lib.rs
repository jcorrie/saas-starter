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
    // console::log_1(&"Starting".into());
    // let model = candle_embed::MODEL.clone();
    // if !model.is_initialised() {
    //     console::log_1(&"Initialising model...".into());
    //     if let Err(e) = model.init_resource() {
    //         console::log_1(&format!("Model init failed: {e}").into());
    //         return -1.0;
    //     }
    //     console::log_1(&"Model initialised.".into());
    // }
    // let tokenizer = candle_embed::TOKENIZER.clone();
    // if !tokenizer.is_initialised() {
    //     console::log_1(&"Initialising tokenizer...".into());
    //     if let Err(e) = tokenizer.init_resource() {
    //         console::log_1(&format!("Tokenizer init failed: {e}").into());
    //         return -1.0;
    //     }
    //     console::log_1(&"Tokenizer initialised.".into());
    // }

    // let embeddings = match candle_embed::embed_batch(&[text1, text2]) {
    //     Ok(e) => e,
    //     Err(e) => {
    //         console::log_1(&format!("Embedding failed: {e}").into());
    //         return -1.0;
    //     }
    // };
    // let a = embeddings.get(0).expect("Can't get first embedding");
    // let b = embeddings.get(1).expect("Can't get second embedding");
    // console::log_1(&"end".into());
    // match candle_embed::cosine_similarity(&a, &b) {
    //     Ok(s) => s,
    //     Err(e) => {
    //         console::log_1(&format!("Similarity failed: {e}").into());
    //         -1.0
    //     }
    // }
}
