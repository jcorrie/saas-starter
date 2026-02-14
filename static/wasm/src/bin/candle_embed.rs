use anyhow::{Error as E, Result};
use candle_core::{DType, Tensor, D};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config};
use clap::Parser;
use hf_hub::{api::sync::Api, Repo, RepoType};
use tokenizers::Tokenizer;
use candle_examples;
use tracing_chrome::ChromeLayerBuilder;
use tracing_subscriber::prelude::*;


#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run on CPU rather than on GPU.
    #[arg(long)]
    cpu: bool,

    /// Enable tracing (generates a trace-timestamp.json file).
    #[arg(long)]
    tracing: bool,

    /// When set, compute embeddings for this prompt.
    #[arg(long)]
    prompt: Option<String>,

    /// L2 normalization for embeddings.
    #[arg(long, default_value = "true")]
    normalize_embeddings: bool,

    #[arg(long)]
    tokenizer: Option<String>,

    #[arg(long)]
    model: Option<String>,

    /// Comma-separated list of model files
    #[arg(long)]
    model_files: Option<String>,
}

impl Args {
    fn build_model_and_tokenizer(&self) -> anyhow::Result<(BertModel, Tokenizer)> {
        let model_name = match self.model.as_ref() {
            Some(model) => model.to_string(),
            None => "sentence-transformers/all-MiniLM-L6-v2".to_string(),
        };

        let api = Api::new()?;
        let repo = api.repo(Repo::new(model_name.to_string(), RepoType::Model));

        let model_files = match &self.model_files {
            Some(files) => files
                .split(',')
                .map(std::path::PathBuf::from)
                .collect::<Vec<_>>(),
            None => vec![repo.get("model.safetensors")?],
        };

        let tokenizer_file = match &self.tokenizer {
            Some(file) => std::path::PathBuf::from(file),
            None => repo.get("tokenizer.json")?,
        };

        let config_file = repo.get("config.json")?;
        let config: Config = serde_json::from_reader(std::fs::File::open(config_file)?)?;

        let device = candle_examples::device(self.cpu)?;

        let tokenizer = Tokenizer::from_file(tokenizer_file).map_err(E::msg)?;

        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&model_files, DType::F32, &device)
        }?;

        let model = BertModel::load(vb, &config)?;
        Ok((model, tokenizer))
    }
}

fn encode(
    model: &BertModel,
    tokenizer: &Tokenizer,
    examples: Vec<String>,
) -> Result<Tensor> {
    let device = &model.device;

    let encodings = tokenizer.encode_batch(examples, true).map_err(E::msg)?;

    let input_ids = Tensor::stack(
        &encodings
            .iter()
            .map(|e| Tensor::from_slice(e.get_ids(), e.get_ids().len(), device))
            .collect::<Result<Vec<_>, _>>()?,
        0,
    )?;

    let token_type_ids = Tensor::zeros(input_ids.shape(), DType::U32, device)?;

    let attention_mask = Tensor::stack(
        &encodings
            .iter()
            .map(|e| {
                Tensor::from_slice(e.get_attention_mask(), e.get_attention_mask().len(), device)
            })
            .collect::<Result<Vec<_>, _>>()?,
        0,
    )?;

    let hidden_states = model.forward(&input_ids, &token_type_ids, Some(&attention_mask))?;

    // Mean pooling over non-padding tokens
    let mask = attention_mask.unsqueeze(2)?.to_dtype(DType::F32)?;
    let masked = hidden_states.broadcast_mul(&mask)?;
    let summed = masked.sum(1)?;
    let counts = mask.sum(1)?;
    let pooled = summed.broadcast_div(&counts)?;

    div_l2_norm(&pooled)
}

fn div_l2_norm(v: &Tensor) -> Result<Tensor> {
    let l2_norm = v.sqr()?.sum_keepdim(D::Minus1)?.sqrt()?;
    Ok(v.broadcast_div(&l2_norm)?)
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let _guard = if args.tracing {
        println!("tracing...");
        let (chrome_layer, guard) = ChromeLayerBuilder::new().build();
        tracing_subscriber::registry().with(chrome_layer).init();
        Some(guard)
    } else {
        None
    };

    let (model, tokenizer) = args.build_model_and_tokenizer()?;

    if let Some(prompt) = args.prompt {
        let emb = encode(&model, &tokenizer, vec![prompt])?;
        println!("Embedding: {emb}");
    } else {
        let queries = vec![
            "are judo throws allowed in wrestling?".to_string(),
            "how to become a radiology technician in michigan?".to_string(),
        ];

        let passages = vec![
            "Since you're reading this, you are probably someone from a judo background or someone who is just wondering how judo techniques can be applied under wrestling rules. So without further ado, let's get to the question. Are Judo throws allowed in wrestling? Yes, judo throws are allowed in freestyle and folkstyle wrestling. You only need to be careful to follow the slam rules when executing judo throws. In wrestling, a slam is lifting and returning an opponent to the mat with unnecessary force.".to_string(),
            "Below are the basic steps to becoming a radiologic technologist in Michigan:Earn a high school diploma. As with most careers in health care, a high school education is the first step to finding entry-level employment. Taking classes in math and science, such as anatomy, biology, chemistry, physiology, and physics, can help prepare students for their college studies and future careers.Earn an associate degree. Entry-level radiologic positions typically require at least an Associate of Applied Science. Before enrolling in one of these degree programs, students should make sure it has been properly accredited by the Joint Review Committee on Education in Radiologic Technology (JRCERT).Get licensed or certified in the state of Michigan.".to_string(),
        ];

        let emb_query = encode(&model, &tokenizer, queries)?;
        let emb_passage = encode(&model, &tokenizer, passages)?;

        let scores = (emb_query.matmul(&emb_passage.t()?)? * 100.0)?;
        println!("scores: {scores}");
    }

    Ok(())
}