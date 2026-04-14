mod embedding;
mod loader;
mod model;
mod pooling;
mod tokenize;

use crate::combi_log;
use crate::common::{EmbeddingService, SharedResource};
use crate::queue::{EmbeddingRequest, EmbeddingResponse};
use crate::state::{BURN_EMBEDDING_PROVIDER, BURN_MODEL, BURN_TOKENIZER};

use burn::backend::Wgpu;
use burn::backend::wgpu::{WgpuDevice, graphics::AutoGraphicsApi, init_setup_async};
use burn::tensor::Tensor;
use burn::tensor::linalg::cosine_similarity;
use model::MiniLmModel;
use pooling::{mean_pooling, normalize_l2};
use tokenize::tokenize_batch;
use tokenizers::Tokenizer;
type B = Wgpu<f32>;
use anyhow::{Result, anyhow};
use std::sync::{Arc, Mutex, OnceLock};

pub struct BurnTokenizer {
    tokenizer: Tokenizer,
}
pub type EmbeddingModel = OnceLock<Arc<Mutex<MiniLmModel<B>>>>;

pub type EmbeddingTokenizer = OnceLock<Arc<BurnTokenizer>>;

pub struct BurnEmbeddingProvider {
    embedding_model: Arc<Mutex<MiniLmModel<B>>>,
    tokenizer: Arc<BurnTokenizer>,
    device: WgpuDevice,
}
pub struct EmbeddingIntermediateRepresentation {
    id: u64,
    emb1: Tensor<B, 1>,

    emb2: Tensor<B, 1>,
}
impl EmbeddingService for BurnEmbeddingProvider {
    async fn similarity_batch(
        &self,
        requests: Vec<EmbeddingRequest>,
    ) -> Result<Vec<EmbeddingResponse>> {
        combi_log!("Running inference...");
        let similarity_pairs: Vec<&str> = requests
            .iter()
            .flat_map(|x| [x.text1.as_str(), x.text2.as_str()])
            .collect();
        let num_sentences = &similarity_pairs.len();

        // Tokenize and prepare input tensors
        let (input_ids, attention_mask) =
            tokenize_batch::<B>(&self.tokenizer.tokenizer, &similarity_pairs, &self.device);

        // Forward pasjs
        let _t0 = web_time::Instant::now();

        let model_arc = BURN_MODEL.get_resource()?;

        let _t1 = web_time::Instant::now();

        // Scope the lock so it's dropped BEFORE any .await
        let embeddings = {
            let model = model_arc
                .lock()
                .map_err(|_| anyhow::anyhow!("Model mutex poisoned"))?;
            let output = model.forward(input_ids, attention_mask.clone(), None);

            // Mean pooling + L2 normalize (sentence-transformers default)
            let embeddings = mean_pooling(output.hidden_states, attention_mask);

            normalize_l2(embeddings)
        }; // <-- Mutex guard dropped here, BEFORE the .await below
        let [_, hidden_size] = embeddings.dims();
        let mut squeezed_embeddings: Vec<Tensor<B, 1>> = Vec::with_capacity(*num_sentences);
        for i in 0..*num_sentences {
            let embedding: Tensor<B, 1> = embeddings
                .clone()
                .slice([i..i + 1, 0..hidden_size])
                .squeeze();
            squeezed_embeddings.push(embedding);
        }

        let intermediate_rep: Vec<EmbeddingIntermediateRepresentation> = squeezed_embeddings
            .chunks(2)
            .zip(requests.iter())
            .map(|(embs, req)| EmbeddingIntermediateRepresentation {
                id: req.id,
                emb1: embs.first().expect("Can't find emb").clone(),
                emb2: embs.get(1).expect("Can't find emb").clone(),
            })
            .collect();
        let mut responses: Vec<EmbeddingResponse> = Vec::new();
        for run in intermediate_rep.into_iter() {
            let sim_01: f32 = cosine_similarity(run.emb1, run.emb2, 0, None)
                .into_scalar_async()
                .await?;
            let response = EmbeddingResponse {
                id: run.id,
                result: sim_01,
            };
            responses.push(response);
        }

        Ok(responses)
    }
    async fn similarity_one_to_one(&self, text1: &str, text2: &str) -> Result<f32> {
        // Example sentences
        let sentences = vec![text1, text2];

        // Tokenize and prepare input tensors
        let (input_ids, attention_mask) =
            tokenize_batch::<B>(&self.tokenizer.tokenizer, &sentences, &self.device);

        combi_log!("Input shape: {:?}", input_ids.dims());

        // Forward pasjs
        let t0 = web_time::Instant::now();
        combi_log!("Running inference...");

        let model_arc = BURN_MODEL.get_resource()?;

        let t1 = web_time::Instant::now();

        // Scope the lock so it's dropped BEFORE any .await
        let (embeddings, t2, _t3) = {
            let model = model_arc
                .lock()
                .map_err(|_| anyhow::anyhow!("Model mutex poisoned"))?;
            let output = model.forward(input_ids, attention_mask.clone(), None);
            let t2 = web_time::Instant::now();

            // Mean pooling + L2 normalize (sentence-transformers default)
            let embeddings = mean_pooling(output.hidden_states, attention_mask);
            let embeddings = normalize_l2(embeddings);
            let t3 = web_time::Instant::now();
            (embeddings, t2, t3)
        }; // <-- Mutex guard dropped here, BEFORE the .await below
        let [_, hidden_size] = embeddings.dims();
        let t3 = web_time::Instant::now();
        combi_log!("\nSentence embeddings shape: {:?}", embeddings.dims());

        let emb0: Tensor<B, 1> = embeddings.clone().slice([0..1, 0..hidden_size]).squeeze();
        let emb1: Tensor<B, 1> = embeddings.clone().slice([1..2, 0..hidden_size]).squeeze();
        let sim_01: f32 = cosine_similarity(emb0.clone(), emb1.clone(), 0, None)
            .into_scalar_async()
            .await?;
        combi_log!("{}", format!("{:?}, {:?}, {:?}, {:?}", t0, t1, t2, t3));
        Ok(sim_01)
    }
    async fn similarity_lookup(&self, lookup_value: &str, lookup_array: Vec<&str>) -> Result<u32> {
        let mut all_values: Vec<&str> = vec![lookup_value];
        all_values.extend(lookup_array.iter());
        // Tokenize and prepare input tensors
        let (input_ids, attention_mask) =
            tokenize_batch::<B>(&self.tokenizer.tokenizer, &all_values, &self.device);

        let model_arc = BURN_MODEL.get_resource()?;

        let embeddings = {
            let model = model_arc
                .lock()
                .map_err(|_| anyhow::anyhow!("Model mutex poisoned"))?;
            let output = model.forward(input_ids, attention_mask.clone(), None);
            // Mean pooling + L2 normalize (sentence-transformers default)
            let embeddings = mean_pooling(output.hidden_states, attention_mask);
            embeddings
        }; // <-- Mutex guard dropped here, BEFORE the .await below
        let [_, hidden_size] = embeddings.dims();

        let lookup_value_embeddings: Tensor<B, 1> =
            embeddings.clone().slice([0..1, 0..hidden_size]).squeeze();
        if lookup_array.len() == 0 {
            return Err(anyhow!("No values to compare against"));
        };
        let mut nearest_neighbour_idx: u32 = 1u32;
        let mut similarity_to_beat: f32 = 0f32;
        for (i, _value) in lookup_array.iter().enumerate() {
            let target_embeddings: Tensor<B, 1> = embeddings
                .clone()
                .slice([i + 1..i + 2, 0..hidden_size])
                .squeeze();
            let sim_01: f32 = cosine_similarity(
                lookup_value_embeddings.clone(),
                target_embeddings.clone(),
                0,
                None,
            )
            .into_scalar_async()
            .await?;
            if sim_01 > similarity_to_beat {
                similarity_to_beat = sim_01;
                nearest_neighbour_idx = i as u32;
            }
        }
        Ok(nearest_neighbour_idx)
    }
}
impl BurnEmbeddingProvider {
    pub fn init() -> Result<()> {
        BURN_MODEL.init_resource()?;
        combi_log!("Init burn model");
        BURN_TOKENIZER.init_resource()?;
        combi_log!("Init burn tokenizer");
        let model_arc = BURN_MODEL.get_resource()?;
        let tokenizer = BURN_TOKENIZER.get_resource()?;
        let embedding_provider = BurnEmbeddingProvider {
            embedding_model: model_arc,
            tokenizer,
            device: Default::default(),
        };
        combi_log!("Got burn resources");
        let _ = BURN_EMBEDDING_PROVIDER.set(embedding_provider);
        Ok(())
    }
    pub async fn init_async() -> Result<()> {
        let device = WgpuDevice::default();

        // This is the only part that MUST be async on WASM:
        // it calls navigator.gpu.requestAdapter() + requestDevice()
        combi_log!("Initializing WebGPU device...");
        // init_setup_async::<WebGpu>(&device, Default::default()).await;
        init_setup_async::<AutoGraphicsApi>(&device, Default::default()).await;
        combi_log!("WebGPU device ready");

        // Now load model + tokenizer (only once!)
        combi_log!("Loading model weights...");
        let (model, tokenizer) = MiniLmModel::<B>::pretrained_from_bytes(&device)
            .map_err(|e| anyhow::anyhow!("{}", e))?;
        combi_log!("Model loaded");

        let _ = BURN_MODEL.set(Arc::new(Mutex::new(model)));
        let _ = BURN_TOKENIZER.set(Arc::new(BurnTokenizer { tokenizer }));

        let model_arc = BURN_MODEL.get().unwrap().clone();
        let tokenizer_arc = BURN_TOKENIZER.get().unwrap().clone();

        let embedding_provider = BurnEmbeddingProvider {
            embedding_model: model_arc,
            tokenizer: tokenizer_arc,
            device,
        };

        let _ = BURN_EMBEDDING_PROVIDER.set(embedding_provider);
        combi_log!("Burn embedding provider ready");
        Ok(())
    }
}
impl SharedResource<Mutex<MiniLmModel<B>>> for EmbeddingModel {
    fn get_resource(&self) -> anyhow::Result<Arc<Mutex<MiniLmModel<B>>>> {
        let resource = self.get();
        match resource {
            // This is extremely expenseive - need to figure out the Arc issue.
            Some(t) => Ok(Arc::clone(t)),
            None => Err(anyhow::anyhow!("Embedding model not yet loaded.")),
        }
    }
    fn init_resource(&self) -> anyhow::Result<()> {
        let device = Default::default();
        println!("Loading model...");
        let (model, _tokenizer) = MiniLmModel::<B>::pretrained_from_bytes(&device)?;
        let _ = BURN_MODEL.set(Arc::new(Mutex::new(model)));
        Ok(())
    }
    fn is_initialised(&self) -> bool {
        let resource = self.get_resource();
        match resource {
            Ok(_) => true,
            Err(_) => false,
        }
    }
}
impl SharedResource<BurnTokenizer> for EmbeddingTokenizer {
    fn get_resource(&self) -> anyhow::Result<std::sync::Arc<BurnTokenizer>> {
        let resource = self.get();
        match resource {
            Some(t) => Ok(t.clone()),
            None => Err(anyhow::anyhow!("Model not yet loaded.")),
        }
    }
    fn init_resource(&self) -> anyhow::Result<()> {
        let device = Default::default();
        println!("Loading model...");
        let (_model, tokenizer) = MiniLmModel::<B>::pretrained_from_bytes(&device)?;
        let _ = BURN_TOKENIZER.set(Arc::new(BurnTokenizer { tokenizer }));
        Ok(())
    }
    fn is_initialised(&self) -> bool {
        let resource = self.get_resource();
        match resource {
            Ok(_) => true,
            Err(_) => false,
        }
    }
}
pub fn run_burn() -> Result<(), Box<dyn std::error::Error>> {
    let device = Default::default();

    // Load pretrained model and tokenizer (downloads from HuggingFace)
    println!("Loading model...");
    // let (model, tokenizer) = MiniLmModel::<B>::pretrained(&device, Default::default(), None)?;
    BURN_MODEL.init_resource()?;
    let model_arc = BURN_MODEL.get_resource()?;
    let model = model_arc
        .lock()
        .map_err(|_| anyhow::anyhow!("Model mutex poisoned"))?;
    BURN_TOKENIZER.init_resource()?;
    let tokenizer = &BURN_TOKENIZER.get_resource()?;

    // Example sentences
    let sentences = vec![
        "This is an example sentence.",
        "Each sentence is converted to a vector.",
        "Rust is a systems programming language.",
    ];

    println!("\nEncoding {} senences...", sentences.len());

    // Tokenize and prepare input tensors
    let (input_ids, attention_mask) =
        tokenize_batch::<B>(&tokenizer.tokenizer, &sentences, &device);

    println!("Input shape: {:?}", input_ids.dims());

    // Forward pass
    println!("Running inference...");
    let output = model.forward(input_ids, attention_mask.clone(), None);

    // Mean pooling + L2 normalize (sentence-transformers default)
    let embeddings = mean_pooling(output.hidden_states, attention_mask);
    let embeddings = normalize_l2(embeddings);

    let [_, hidden_size] = embeddings.dims();
    println!("\nSentence embeddings shape: {:?}", embeddings.dims());

    // Print embeddings (first 5 dimensions of each)
    let embeddings_data = embeddings.to_data();
    for (i, sentence) in sentences.iter().enumerate() {
        let start = i * hidden_size;
        let values: Vec<f32> = (0..5)
            .map(|j| embeddings_data.as_slice::<f32>().unwrap()[start + j])
            .collect();
        println!("\n\"{}\"", sentence);
        println!("  First 5 dims: {:?}...", values);
    }

    // Compute cosine similarity between sentences
    let emb0: Tensor<B, 1> = embeddings.clone().slice([0..1, 0..hidden_size]).squeeze();
    let emb1: Tensor<B, 1> = embeddings.clone().slice([1..2, 0..hidden_size]).squeeze();
    let emb2: Tensor<B, 1> = embeddings.clone().slice([2..3, 0..hidden_size]).squeeze();

    let sim_01: f32 = cosine_similarity(emb0.clone(), emb1.clone(), 0, None).into_scalar();
    let sim_02: f32 = cosine_similarity(emb0, emb2.clone(), 0, None).into_scalar();
    let sim_12: f32 = cosine_similarity(emb1, emb2, 0, None).into_scalar();

    println!("\nCosine similarities:");
    println!("  Sentence 0 vs 1: {:.4}", sim_01);
    println!("  Sentence 0 vs 2: {:.4}", sim_02);
    println!("  Sentence 1 vs 2: {:.4}", sim_12);

    Ok(())
}
