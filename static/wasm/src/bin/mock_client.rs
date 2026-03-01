use anyhow::Result;
use anyhow::anyhow;
use excel_embed::burn_wrapper;
use excel_embed::burn_wrapper::BurnEmbeddingProvider;
use excel_embed::common::EmbeddingService;
use excel_embed::queue::EmbeddingResponse;
use excel_embed::queue::{EmbeddingRequest, Queue};
use excel_embed::{BURN_EMBEDDING_PROVIDER, REQUEST_QUEUE};
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::{Rng, SeedableRng};
use std::sync::{Arc, Mutex, OnceLock};
use tokio::time::Instant;
use tokio::time::{Duration, sleep};
/// 20 sentence-embedding pairs covering a mix of topics so we get a spread of
/// similarity scores (near-duplicates, related, and unrelated).
const NUM_TEST_PAIRS: u32 = 180;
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

#[derive(Clone, Debug)]
struct MockRequest {
    request: EmbeddingRequest,
    similarity: Option<f32>,
}
impl MockRequest {
    fn update_similarity(&mut self, similarity: f32) {
        self.similarity = Some(similarity);
    }
}
static MOCK_REQUESTS: OnceLock<Arc<Mutex<Vec<MockRequest>>>> = OnceLock::new();

#[tokio::main]
async fn main() -> Result<()> {
    init_model().await;
    let t0 = Instant::now();
    println!("=== Mock Client — Queue Stress Test ===\n");

    Queue::init()?;
    let mut mock_requests: Vec<MockRequest> = Vec::new();

    let mut rng = StdRng::from_os_rng();
    for (i, round) in (1..=NUM_TEST_PAIRS).enumerate() {
        let &(text1, text2) = SENTENCE_PAIRS.choose(&mut rng).unwrap();
        let request = EmbeddingRequest {
            id: i as u64,
            text1: text1.to_string(),
            text2: text2.to_string(),
        };
        let mockrequest = MockRequest {
            request,
            similarity: None,
        };
        mock_requests.push(mockrequest);
    }
    let _ = MOCK_REQUESTS.set(Arc::new(Mutex::new(mock_requests.clone())));

    // // ---------- producer task ----------
    // tokio::spawn(async move {
    for (i, request) in mock_requests.iter().enumerate() {
        let request = EmbeddingRequest {
            id: i as u64,
            text1: request.request.text1.to_string(),
            text2: request.request.text2.to_string(),
        };

        let similarities = similarity_one_to_one(request).await;
        match similarities {
            Some(s) => {
                for response in s.iter() {
                    let response_id = response.id;
                    MOCK_REQUESTS
                        .get()
                        .unwrap()
                        .try_lock()
                        .unwrap()
                        .iter_mut()
                        .find(|x| x.request.id == response_id)
                        .unwrap()
                        .update_similarity(response.result);
                }
            }
            None => continue,
        }

        // Simulate a short delay between bursts
        // let delay_ms = rng.random_range(300..=600);
        // sleep(Duration::from_millis(delay_ms)).await;
    }
    let t_end = Instant::now();
    dbg!(MOCK_REQUESTS.get().unwrap().try_lock().unwrap());
    let duration = t_end - t0;
    let per_pair = duration / NUM_TEST_PAIRS;
    dbg!("Running time: {}", duration);
    dbg!("Time per pair: {}", per_pair);
    // });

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
pub async fn similarity_one_to_one(request: EmbeddingRequest) -> Option<Vec<EmbeddingResponse>> {
    let request_id = request.id.clone();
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
        let results = provider.similarity_batch(requests).await.ok()?;
        let relevant_result: Vec<EmbeddingResponse> =
            results.into_iter().collect::<Vec<EmbeddingResponse>>();
        Some(relevant_result)
    } else {
        None
    }
}
