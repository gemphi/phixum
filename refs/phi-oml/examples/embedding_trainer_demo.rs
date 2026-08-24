//! Embedding Trainer Demo — trains word embeddings locally every 3 minutes.
//!
//! Loads pretrained GloVe vectors if available, then continuously trains
//! on a local text corpus using skip-gram with negative sampling.
//!
//! Run with:
//!   cargo run --example embedding_trainer_demo --features nlp --release
//!
//! Optional: place `glove.6B.50d.txt` in `crates/phi-oml/data/` to start
//! from pretrained vectors (download from https://nlp.stanford.edu/projects/glove/)

use phi_oml::nlp::{EmbeddingTrainer, TrainingConfig};
use std::path::Path;
use std::time::{Duration, Instant};

/// Sample corpus for training when no external file is provided.
/// This is public domain text (excerpts from various sources).
const SAMPLE_CORPUS: &str = r#"
the king and queen ruled the kingdom with wisdom and grace
the prince and princess lived in the castle by the river
a man and a woman walked through the garden in the morning
the dog chased the cat across the yard and over the fence
birds fly south in winter and return north in spring
the sun rises in the east and sets in the west every day
water flows downhill from mountains to valleys and into the sea
trees grow tall in forests where rain falls abundantly
fish swim in rivers lakes and oceans around the world
the moon orbits the earth while the earth orbits the sun
computers process data using algorithms and mathematical logic
software engineers write code to solve complex problems
machine learning models learn patterns from training data
neural networks consist of layers of interconnected nodes
natural language processing helps computers understand human text
word embeddings represent words as dense numerical vectors
similar words have similar vector representations in embedding space
the distance between word vectors captures semantic relationships
king minus man plus woman approximately equals queen
paris is to france as london is to england
music fills the concert hall with beautiful melodies
artists paint pictures that capture moments in time
writers craft stories that transport readers to other worlds
scientists discover new knowledge through careful experimentation
engineers build bridges roads and buildings that serve society
doctors heal patients using medicine and surgical techniques
teachers educate students preparing them for future challenges
farmers grow crops that feed communities around the world
"#;

/// Number of training cycles to run (each is 3 minutes by default).
const MAX_CYCLES: usize = 5;

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║   phi-ml Embedding Trainer — 3-Minute Training Cycles   ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    // Use short cycles for demo (10 seconds instead of 3 minutes)
    // Change to Duration::from_secs(180) for real training
    let config = TrainingConfig {
        cycle_duration: Duration::from_secs(10),
        embedding_dim: 50,
        window_size: 5,
        negative_samples: 5,
        learning_rate: 0.025,
        min_count: 1,
    };

    let mut trainer = EmbeddingTrainer::new(config);

    // Try to load pretrained GloVe vectors
    let glove_path = Path::new("data/glove.6B.50d.txt");
    if glove_path.exists() {
        print!("Loading GloVe vectors from {}... ", glove_path.display());
        match trainer.load_glove(glove_path) {
            Ok(count) => println!("loaded {} words ({}D)", count, trainer.embedding_dim()),
            Err(e) => println!("failed: {}", e),
        }
    } else {
        println!("No GloVe file at data/glove.6B.50d.txt — training from scratch");
        println!("(Download from https://nlp.stanford.edu/projects/glove/ for better results)\n");
    }

    // Load corpus — use external file if available, otherwise sample
    let corpus = load_corpus();
    println!("Corpus: {} characters, ~{} tokens", corpus.len(), corpus.split_whitespace().count());

    // Ingest corpus into vocabulary
    let token_count = trainer.ingest_text(&corpus);
    println!("Vocabulary: {} unique words from {} tokens\n", trainer.vocab_size(), token_count);

    // Training loop — runs cycles until MAX_CYCLES
    let total_start = Instant::now();

    for cycle in 1..=MAX_CYCLES {
        println!("━━━ Cycle {}/{} ━━━", cycle, MAX_CYCLES);
        let cycle_start = Instant::now();

        let pairs = trainer.train_cycle(&corpus);

        let elapsed = cycle_start.elapsed();
        println!("  Trained on {} word pairs in {:.1}s", pairs, elapsed.as_secs_f64());
        println!("  Throughput: {:.0} pairs/sec", pairs as f64 / elapsed.as_secs_f64());

        // Query some relationships after each cycle
        let embedding = trainer.to_embedding();
        print_neighbors(&embedding, "king", 5);
        print_neighbors(&embedding, "computer", 5);
        print_neighbors(&embedding, "water", 5);
        println!();
    }

    let total_elapsed = total_start.elapsed();
    println!("══════════════════════════════════════════════════════════");
    println!("Training complete: {} cycles in {:.1}s", MAX_CYCLES, total_elapsed.as_secs_f64());
    println!("Final vocabulary: {} words, {}D embeddings", trainer.vocab_size(), trainer.embedding_dim());

    // Save trained embeddings
    let output_path = Path::new("data/trained_embeddings.txt");
    std::fs::create_dir_all("data").ok();
    match trainer.save(output_path) {
        Ok(()) => println!("Saved to: {}", output_path.display()),
        Err(e) => println!("Save failed: {}", e),
    }

    // Final demo: analogy queries
    println!("\n━━━ Analogy Demo ━━━");
    let embedding = trainer.to_embedding();
    if let (Some(d1), Some(d2)) = (embedding.distance("king", "queen"), embedding.distance("king", "dog")) {
        println!("  distance(king, queen) = {:.4}", d1);
        println!("  distance(king, dog)   = {:.4}", d2);
        println!("  king is closer to queen than to dog: {}", d1 < d2);
    }
}

fn print_neighbors(embedding: &phi_oml::nlp::MLWordEmbedding, word: &str, count: usize) {
    match embedding.nearest_neighbors(word, count) {
        Ok(neighbors) => {
            let neighbor_str: Vec<String> = neighbors
                .iter()
                .map(|(w, sim)| format!("{}({:.3})", w, sim))
                .collect();
            println!("  {} → [{}]", word, neighbor_str.join(", "));
        }
        Err(_) => println!("  {} → (not in vocabulary)", word),
    }
}

fn load_corpus() -> String {
    // Try loading from external corpus file
    let corpus_path = Path::new("data/corpus.txt");
    if corpus_path.exists() {
        if let Ok(text) = std::fs::read_to_string(corpus_path) {
            println!("Loaded corpus from: {}", corpus_path.display());
            return text;
        }
    }

    // Fall back to built-in sample
    println!("Using built-in sample corpus (place custom text in data/corpus.txt)");
    SAMPLE_CORPUS.to_string()
}
