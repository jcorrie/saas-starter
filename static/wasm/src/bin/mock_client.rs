use anyhow::Result;
use excel_embed::burn;
use excel_embed::burn::{BURN_EMBEDDING_PROVIDER, BurnEmbeddingProvider};
use excel_embed::common::EmbeddingService;
use excel_embed::queue::{EmbeddingRequest, EmbeddingRequestKind, Queue};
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
    REQUEST_QUEUE.set(queue);

    // ---------- producer task ----------
    tokio::spawn(async move {
        let mut rng = StdRng::from_os_rng();
        let mut next_id: u64 = 0;

        // Dump 5 rounds of random chunks (3–10 requests each)
        for round in 1..=5 {
            let chunk_size = rng.random_range(3..=10);
            let mut chunk: Vec<EmbeddingRequest> = Vec::with_capacity(chunk_size);

            for _ in 0..chunk_size {
                let &(text1, text2) = SENTENCE_PAIRS.choose(&mut rng).unwrap();
                chunk.push(EmbeddingRequest {
                    id: next_id,
                    kind: EmbeddingRequestKind::OneToOne {
                        text1: text1.to_string(),
                        text2: text2.to_string(),
                    },
                });
                next_id += 1;
            }

            {
                let mut q = REQUEST_QUEUE
                    .get()
                    .expect("Queue not initialised")
                    .lock()
                    .unwrap();
                println!(
                    "[producer] round {round}: pushing {chunk_size} requests  (queue len before: {})",
                    q.len()
                );
                for req in &chunk {
                    match &req.kind {
                        EmbeddingRequestKind::OneToOne { text1, text2 } => {
                            println!(
                                "           id={:>3}  \"{}\" ↔ \"{}\"",
                                req.id,
                                truncate(text1, 40),
                                truncate(text2, 40),
                            );
                        }
                    }
                }
                q.push_many(chunk);
                println!("           queue len after: {}\n", q.len());
            }

            // Simulate a short delay between bursts
            let delay_ms = rng.random_range(50..=300);
            sleep(Duration::from_millis(delay_ms)).await;
        }

        println!("[producer] done — submitted {} total requests\n", next_id);
        next_id
    });

    // ---------- consumer task ----------
    tokio::spawn(async move {
        loop {
            let batch = {
                REQUEST_QUEUE
                    .get()
                    .expect("Queue not initialized")
                    .lock()
                    .expect("Queue mutex poisoned")
                    .next_batch()
            };

            match batch {
                Some(batch) => {
                    println!("[consumer] processing batch of {} requests", batch.len());
                    for req in &batch {
                        match &req.kind {
                            EmbeddingRequestKind::OneToOne { text1, text2 } => {
                                // Simulate inference latency
                                sleep(Duration::from_millis(20)).await;

                                let score = similarity_one_to_one(text1, text2).await;
                                println!(
                                    "           id={:>3}  score={:.4}  \"{}\" ↔ \"{}\"",
                                    req.id,
                                    score,
                                    truncate(text1, 35),
                                    truncate(text2, 35),
                                );
                            }
                        }
                    }
                    println!();
                }
                None => {
                    // Nothing in queue — poll again after a short sleep
                    sleep(Duration::from_millis(50)).await;
                }
            }
        }
    });
    Ok(())
}

/// Truncate a string for display, appending "…" if it was longer.
fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{truncated}…")
    }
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
pub async fn similarity_one_to_one(text1: &str, text2: &str) -> f32 {
    let provider = burn::BURN_EMBEDDING_PROVIDER
        .get()
        .expect("Can't read provider");
    let similarity: f32 = provider
        .similarity_one_to_one(text1, text2)
        .await
        .expect("Error  retrieving similarity");
    similarity
}
