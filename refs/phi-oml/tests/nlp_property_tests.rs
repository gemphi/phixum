//! Property-based tests for NLP models (MLWordEmbedding and MLGazetteer).
//!
//! Feature: phi-ml-apple-task-apis, Task 8.3: Write property tests for NLP models
//!
//! **Validates: Requirements 8.5, 8.6**

#![cfg(feature = "nlp")]

use phi_oml::nlp::{MLGazetteer, MLWordEmbedding};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a random word (lowercase alphabetic, 2-8 chars).
fn arb_word() -> impl Strategy<Value = String> {
    "[a-z]{2,8}"
}

/// Generate a random embedding vector of a given dimension.
fn arb_vector(dim: usize) -> impl Strategy<Value = Vec<f32>> {
    proptest::collection::vec(-1.0f32..1.0f32, dim)
}

/// Generate a vocabulary of 2-10 words with embedding vectors of dimension 4-16.
fn arb_word_embedding() -> impl Strategy<Value = (MLWordEmbedding, Vec<String>)> {
    (4usize..=16usize).prop_flat_map(|dim| {
        // Generate 2-10 unique words with their vectors
        proptest::collection::hash_map(arb_word(), arb_vector(dim), 2..=10).prop_map(|vocab| {
            let words: Vec<String> = vocab.keys().cloned().collect();
            let embedding = MLWordEmbedding::new(vocab);
            (embedding, words)
        })
    })
}

/// Generate a random entity label (uppercase, 2-6 chars).
fn arb_label() -> impl Strategy<Value = String> {
    "[A-Z]{2,6}"
}

/// Generate a random entity text (lowercase alphabetic, 2-10 chars).
fn arb_entity_text() -> impl Strategy<Value = String> {
    "[a-z]{2,10}"
}

/// Generate a gazetteer with 1-8 entries and a text that contains some of them.
fn arb_gazetteer_with_text() -> impl Strategy<Value = (MLGazetteer, Vec<(String, String)>, String)>
{
    proptest::collection::vec((arb_entity_text(), arb_label()), 1..=8).prop_flat_map(|entries| {
        // Build text that includes some of the entity texts separated by spaces
        let entries_clone = entries.clone();
        let entity_texts: Vec<String> = entries.iter().map(|(t, _)| t.clone()).collect();

        // Generate a text that embeds 1-3 of the entities with filler words
        let num_entities = std::cmp::min(entity_texts.len(), 3);
        let filler_words = proptest::collection::vec("[a-z]{3,6}", 0..=4);

        (Just(entries_clone), Just(entity_texts), filler_words, 1..=num_entities).prop_map(
            move |(entries, entity_texts, fillers, n_embed)| {
                // Build text by interleaving filler words and entity texts
                let mut parts: Vec<String> = Vec::new();
                for filler in &fillers {
                    parts.push(filler.clone());
                }
                for entity in entity_texts.iter().take(n_embed) {
                    parts.push(entity.clone());
                }
                let text = parts.join(" ");
                let gazetteer = MLGazetteer::new(&entries);
                (gazetteer, entries, text)
            },
        )
    })
}

// ─── Property 16: Word Embedding Distance Symmetry ──────────────────────────
// **Validates: Requirements 8.5**
//
// For all word embeddings and any two words a, b in the vocabulary:
// distance(a, b) == distance(b, a)

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_word_embedding_distance_symmetry(
        (embedding, words) in arb_word_embedding()
    ) {
        // Test all pairs of words in the vocabulary
        for i in 0..words.len() {
            for j in (i + 1)..words.len() {
                let word_a = &words[i];
                let word_b = &words[j];

                let dist_ab = embedding.distance(word_a, word_b);
                let dist_ba = embedding.distance(word_b, word_a);

                // Both should be Some (both words are in vocabulary)
                prop_assert!(
                    dist_ab.is_some(),
                    "distance({}, {}) should be Some", word_a, word_b
                );
                prop_assert!(
                    dist_ba.is_some(),
                    "distance({}, {}) should be Some", word_b, word_a
                );

                let d_ab = dist_ab.unwrap();
                let d_ba = dist_ba.unwrap();

                // Symmetry: distance(a, b) == distance(b, a)
                prop_assert!(
                    (d_ab - d_ba).abs() < 1e-6,
                    "distance({}, {}) = {} != distance({}, {}) = {} - symmetry violated",
                    word_a, word_b, d_ab, word_b, word_a, d_ba
                );
            }
        }
    }
}

// ─── Property 17: Gazetteer Match Validity ──────────────────────────────────
// **Validates: Requirements 8.6**
//
// For all gazetteers and input texts, every match returned by find_matches:
// 1. Has a valid byte range within the text (range.start < range.end <= text.len())
// 2. The substring at that range exists in the gazetteer dictionary

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_gazetteer_match_ranges_are_valid_substrings(
        (gazetteer, entries, text) in arb_gazetteer_with_text()
    ) {
        let matches = gazetteer.find_matches(&text);

        for (range, label, confidence) in &matches {
            // Range must be valid within the text
            prop_assert!(
                range.start < range.end,
                "Match range {}..{} is empty or inverted",
                range.start, range.end
            );
            prop_assert!(
                range.end <= text.len(),
                "Match range {}..{} exceeds text length {}",
                range.start, range.end, text.len()
            );

            // The substring at the range must be a valid UTF-8 slice
            let substring = &text[range.clone()];

            // The substring must exist as an entity_text in the dictionary
            let found_in_dict = entries.iter().any(|(entity_text, _)| entity_text == substring);
            prop_assert!(
                found_in_dict,
                "Match '{}' at {}..{} is not in the gazetteer dictionary",
                substring, range.start, range.end
            );

            // The label must match the dictionary entry for this entity text
            let expected_label = entries
                .iter()
                .rev() // last entry wins for duplicates
                .find(|(entity_text, _)| entity_text == substring)
                .map(|(_, l)| l.as_str());
            prop_assert_eq!(
                Some(label.as_str()),
                expected_label,
                "Label mismatch for '{}': got '{}', expected {:?}",
                substring, label, expected_label
            );

            // Confidence should be 1.0 for exact matches
            prop_assert!(
                (*confidence - 1.0).abs() < 1e-6,
                "Confidence for exact match should be 1.0, got {}",
                confidence
            );
        }
    }
}
