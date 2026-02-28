use anyhow::Result;
use excel_embed::burn;
use excel_embed::burn::{BURN_EMBEDDING_PROVIDER, BurnEmbeddingProvider};
use excel_embed::common::EmbeddingService;
use excel_embed::queue::{EmbeddingRequest, Queue};
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::{Rng, SeedableRng};
use std::sync::{Arc, Mutex, OnceLock};
use tokio::time::{Duration, sleep};

/// 20 sentence-embedding pairs covering a mix of topics so we get a spread of
/// similarity scores (near-duplicates, related, and unrelated).
const SENTENCE_PAIRS: &[(&str, &str)] = &[
    // Near-duplicates / paraphrases
    ("The cat sat on the mat.", "A cat was sitting on the mat."),
    (
        "She enjoys reading books in the evening.",
        "In the evening she likes to read books.",
    ),
    (
        "The stock market rallied sharply today.",
        "Equities surged on the exchange this morning.",
    ),
    (
        "Rust is a systems programming language.",
        "Rust is a language designed for systems programming.",
    ),
    (
        "It is raining heavily outside.",
        "There is a heavy downpour outside right now.",
    ),
    // Related but different
    (
        "Machine learning models require large datasets.",
        "Deep learning has transformed computer vision.",
    ),
    (
        "The Eiffel Tower is in Paris.",
        "Paris is the capital of France.",
    ),
    (
        "Electric vehicles are becoming more popular.",
        "Battery technology is advancing rapidly.",
    ),
    (
        "The patient was diagnosed with pneumonia.",
        "Antibiotics are used to treat bacterial infections.",
    ),
    (
        "WebAssembly enables near-native performance in browsers.",
        "JavaScript is the most widely used web language.",
    ),
    // Moderately related
    (
        "The dog chased the ball across the yard.",
        "Golden retrievers are a popular breed of dog.",
    ),
    (
        "She scored the winning goal in extra time.",
        "The football match ended in a dramatic finish.",
    ),
    (
        "Quantum computers use qubits instead of bits.",
        "Classical computers rely on transistors.",
    ),
    (
        "The restaurant serves excellent Italian food.",
        "I love eating pizza and pasta.",
    ),
    (
        "Solar panels convert sunlight into electricity.",
        "Renewable energy reduces carbon emissions.",
    ),
    // Unrelated
    (
        "The cat sat on the mat.",
        "Interest rates were raised by the central bank.",
    ),
    (
        "Shakespeare wrote Hamlet in the early 1600s.",
        "The boiling point of water is 100 degrees Celsius.",
    ),
    (
        "Bananas are a good source of potassium.",
        "The spacecraft reached orbit after a six-hour ascent.",
    ),
    (
        "She played a beautiful sonata on the piano.",
        "The tectonic plates shifted causing an earthquake.",
    ),
    (
        "He walked to the grocery store to buy milk.",
        "Convolutional neural networks excel at image recognition.",
    ),
];

static REQUEST_QUEUE: OnceLock<Arc<Mutex<Queue>>> = OnceLock::new();
/// Simulates a client that dumps random batches of sentence-pair requests into
/// the shared queue, then a consumer loop drains them batch-by-batch.
#[tokio::main]
async fn main() -> Result<()> {
    init_model().await;
    println!("=== Mock Client — Queue Stress Test ===\n");

    let queue = Arc::new(Mutex::new(Queue::new()));
    let _ = REQUEST_QUEUE.set(queue);

    // ---------- producer task ----------
    tokio::spawn(async move {
        let mut rng = StdRng::from_os_rng();

        for (i, round) in (1..=25).enumerate() {
            let &(text1, text2) = SENTENCE_PAIRS.choose(&mut rng).unwrap();
            let request = EmbeddingRequest {
                id: i as u64,
                text1: text1.to_string(),
                text2: text2.to_string(),
            };

            similarity_one_to_one(request).await;

            // Simulate a short delay between bursts
            let delay_ms = rng.random_range(50..=300);
            sleep(Duration::from_millis(delay_ms)).await;
        }
    });

    // ---------- consumer task ----------
    // tokio::spawn(async move {
    //     loop {
    //         let batch = {
    //             REQUEST_QUEUE
    //                 .get()
    //                 .expect("Queue not initialized")
    //                 .lock()
    //                 .expect("Queue mutex poisoned")
    //                 .next_batch()
    //         };

    //         match batch {
    //             Some(batch) => {
    //                 println!("[consumer] processing batch of {} requests", batch.len());
    //                 for req in &batch {
    //                     // Simulate inference latency
    //                     sleep(Duration::from_millis(20)).await;

    //                     let score = similarity_one_to_one(req.clone()).await;
    //                     println!(
    //                         "           id={:>3}  score={:.4}  \"{}\" ↔ \"",
    //                         req.id, score, req,
    //                     );
    //                 }
    //                 println!();
    //             }
    //             None => {
    //                 // Nothing in queue — poll again after a short sleep
    //                 sleep(Duration::from_millis(50)).await;
    //             }
    //         }
    //     }
    // });
    Ok(())
}
pub async fn init_model() {
    dbg!("Starting to load model");
    match BurnEmbeddingProvider::init_async().await {
        Ok(()) => {
            dbg!("Model initialised.");
        }
        Err(e) => {
            dbg!("Error loading embedding provider: {}", e);
        }
    };
}
pub async fn similarity_one_to_one(request: EmbeddingRequest) -> f32 {
    let provider = burn::BURN_EMBEDDING_PROVIDER
        .get()
        .expect("Can't read provider");
    let similarity: f32 = provider
        .similarity_one_to_one(&request.text1, &request.text2)
        .await
        .expect("Error  retrieving similarity");
    REQUEST_QUEUE.get().unwrap().lock().unwrap().push(request);
    let current_batch_size = REQUEST_QUEUE
        .get()
        .unwrap()
        .lock()
        .unwrap()
        .current_batch_size();
    if current_batch_size >= REQUEST_QUEUE.get().unwrap().lock().unwrap().batch_size {
        todo!();
    };
    similarity
}
