use crate::combi_log;
use crate::common::{EmbeddingService, SharedResource};
use crate::queue::EmbeddingResponse;
use anyhow;
use anyhow::{Error as E, Result};
use candle_core::{D, DType, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config};
use web_time;
// use js_sys;
use std::sync::{Arc, OnceLock};
use tokenizers::Tokenizer;

type EmbeddingTokenizer = OnceLock<Arc<Tokenizer>>;
type EmbeddingModel = OnceLock<Arc<BertModel>>;
pub static MODEL: EmbeddingModel = OnceLock::new();
pub static TOKENIZER: EmbeddingTokenizer = OnceLock::new();

// Embed files at compile time so they're available in WASM
static CONFIG_BYTES: &[u8] = include_bytes!("../../all-MiniLM-L6-v2/config.json");
static MODEL_BYTES: &[u8] = include_bytes!("../../all-MiniLM-L6-v2/model.safetensors");
static TOKENIZER_BYTES: &[u8] = include_bytes!("../../all-MiniLM-L6-v2/tokenizer.json");
/// Cross-platform logging macro: uses web_sys::console on wasm32, println! otherwise.

impl SharedResource<BertModel> for EmbeddingModel {
    fn init_resource(&self) -> Result<()> {
        // Parse config from embedded bytes instead of filesystem
        let config: Config = serde_json::from_slice(CONFIG_BYTES)?;

        let device = candle_core::Device::Cpu;

        // Load safetensors from in-memory buffer instead of mmap
        let vb = VarBuilder::from_buffered_safetensors(MODEL_BYTES.to_vec(), DType::F32, &device)?;

        let model = BertModel::load(vb, &config)?;
        let _ = MODEL.set(Arc::new(model));

        Ok(())
    }
    fn get_resource(&self) -> Result<Arc<BertModel>> {
        let resource = self.get();
        match resource {
            Some(t) => return Ok(t.clone()),
            None => return Err(anyhow::anyhow!("Model not yet loaded.")),
        }
    }
    fn is_initialised(&self) -> bool {
        let resource = self.get_resource();
        match resource {
            Ok(_) => return true,
            Err(_) => return false,
        }
    }
}

impl SharedResource<Tokenizer> for EmbeddingTokenizer {
    fn init_resource(&self) -> Result<()> {
        // Load tokenizer from embedded bytes instead of filesystem
        let tokenizer = Tokenizer::from_bytes(TOKENIZER_BYTES).map_err(E::msg)?;
        let _ = TOKENIZER.set(Arc::new(tokenizer));

        Ok(())
    }
    fn get_resource(&self) -> Result<Arc<Tokenizer>> {
        let resource = self.get();
        match resource {
            Some(t) => return Ok(t.clone()),
            None => return Err(anyhow::anyhow!("Tokenizer not yet loaded.")),
        }
    }
    fn is_initialised(&self) -> bool {
        let resource = self.get_resource();
        match resource {
            Ok(_) => return true,
            Err(_) => return false,
        }
    }
}

fn div_l2_norm(v: &Tensor) -> Result<Tensor> {
    let l2_norm = v.sqr()?.sum_keepdim(D::Minus1)?.sqrt()?;
    Ok(v.broadcast_div(&l2_norm)?)
}

pub fn embed_batch(texts: &[&str]) -> Result<Tensor> {
    let t0 = web_time::Instant::now();
    let device = &MODEL.get_resource()?.device;

    let encodings = TOKENIZER
        .get_resource()?
        .encode_batch(texts.to_vec(), true)
        .map_err(E::msg)?;

    combi_log!("tokenize: {:?}ms", web_time::Instant::now() - t0);
    let t1 = web_time::Instant::now();
    let input_ids = Tensor::stack(
        &encodings
            .iter()
            .map(|e| Tensor::from_slice(e.get_ids(), e.get_ids().len(), &device))
            .collect::<Result<Vec<_>, _>>()?,
        0,
    )?;

    let token_type_ids = Tensor::zeros(input_ids.shape(), DType::U32, &device)?;

    let attention_mask = Tensor::stack(
        &encodings
            .iter()
            .map(|e| {
                Tensor::from_slice(
                    e.get_attention_mask(),
                    e.get_attention_mask().len(),
                    &device,
                )
            })
            .collect::<Result<Vec<_>, _>>()?,
        0,
    )?;
    combi_log!("forward: {:?}ms", web_time::Instant::now() - t1);
    let t2 = web_time::Instant::now();
    combi_log!("tensor prep: {:?}ms", web_time::Instant::now() - t2);
    combi_log!("simd128: {:?}", candle_core::utils::with_simd128());
    let hidden_states =
        MODEL
            .get_resource()?
            .forward(&input_ids, &token_type_ids, Some(&attention_mask))?;

    combi_log!("actual forward: {:?}ms", web_time::Instant::now() - t2);
    let t3 = web_time::Instant::now();

    // Mean pooling over non-padding tokens
    let mask = attention_mask.unsqueeze(2)?.to_dtype(DType::F32)?;
    let masked = hidden_states.broadcast_mul(&mask)?;
    let summed = masked.sum(1)?;
    let counts = mask.sum(1)?;
    let pooled = summed.broadcast_div(&counts)?;
    let result = div_l2_norm(&pooled)?;

    combi_log!("pooling: {:?}ms", web_time::Instant::now() - t3);

    Ok(result)
}

pub fn cosine_similarity(a: &Tensor, b: &Tensor) -> Result<f32> {
    let score = (a * b)?.sum_all()?;
    Ok(score.to_scalar::<f32>()?)
}

static CANDLE_EMBEDDING_PROVIDER: OnceLock<CandleEmbeddingProvider> = OnceLock::new();

pub struct CandleEmbeddingProvider {
    embedding_model: Arc<BertModel>,
    tokenizer: Arc<Tokenizer>,
}

impl CandleEmbeddingProvider {
    pub fn init() -> Result<()> {
        MODEL.init_resource()?;
        combi_log!("Init burn model");
        TOKENIZER.init_resource()?;
        combi_log!("Init burn tokenizer");
        let model_arc = MODEL.get_resource()?;
        let tokenizer = TOKENIZER.get_resource()?;
        let embedding_provider = CandleEmbeddingProvider {
            embedding_model: model_arc,
            tokenizer,
        };
        combi_log!("Got burn resources");
        let _ = CANDLE_EMBEDDING_PROVIDER.set(embedding_provider);
        Ok(())
    }
}
impl EmbeddingService for CandleEmbeddingProvider {
    async fn similarity_batch(
        &self,
        _requests: Vec<crate::queue::EmbeddingRequest>,
    ) -> Result<Vec<EmbeddingResponse>> {
        todo!()
    }
    async fn similarity_one_to_one(&self, text1: &str, text2: &str) -> Result<f32> {
        combi_log!("Starting");
        let model = MODEL.clone();
        if !model.is_initialised() {
            combi_log!("Initialising model...");
            if let Err(e) = model.init_resource() {
                combi_log!("Model init failed: {e}");
                return Err(e);
            }
            combi_log!("Model initialised.");
        }
        let tokenizer = TOKENIZER.clone();
        if !tokenizer.is_initialised() {
            combi_log!("Initialising tokenizer...");
            if let Err(e) = tokenizer.init_resource() {
                return Err(e);
            }
            combi_log!("Tokenizer initialised.");
        }

        let embeddings = match embed_batch(&[text1, text2]) {
            Ok(e) => e,
            Err(e) => {
                return Err(e);
            }
        };
        let a = embeddings.get(0).expect("Can't get first embedding");
        let b = embeddings.get(1).expect("Can't get second embedding");
        combi_log!("end");
        cosine_similarity(&a, &b)
    }
}
