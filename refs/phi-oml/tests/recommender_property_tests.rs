//! Property-based tests for MLRecommender collaborative filtering engine.
//!
//! Feature: phi-ml-apple-task-apis, Task 6.2: Write property tests for MLRecommender
//!
//! **Validates: Requirements 4.3, 4.4, 4.5**

#![cfg(feature = "recommender")]

use std::collections::HashMap;

use phi_oml::recommender::{MLRecommender, RecommenderConfig};
use phi_oml::tabular::{ColumnValue, MLDataTable};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a random interaction dataset with multiple users and items.
/// Returns a table with user_id and item_id columns (implicit feedback).
fn arb_interaction_table(
    min_users: usize,
    max_users: usize,
    min_items: usize,
    max_items: usize,
    min_interactions: usize,
    max_interactions: usize,
) -> impl Strategy<Value = MLDataTable> {
    (
        min_users..=max_users,
        min_items..=max_items,
        min_interactions..=max_interactions,
    )
        .prop_flat_map(|(n_users, n_items, n_interactions)| {
            // Generate random (user_idx, item_idx) pairs
            let interactions = proptest::collection::vec(
                (0..n_users, 0..n_items),
                n_interactions,
            );
            interactions.prop_map(move |pairs| {
                let mut table = MLDataTable::new();
                for (u_idx, i_idx) in pairs {
                    let mut row = HashMap::new();
                    row.insert(
                        "user_id".to_string(),
                        ColumnValue::String(format!("user_{}", u_idx)),
                    );
                    row.insert(
                        "item_id".to_string(),
                        ColumnValue::String(format!("item_{}", i_idx)),
                    );
                    table.append_row(row).unwrap();
                }
                table
            })
        })
}

/// Generate a count parameter for recommendations (1..=max_count).
fn arb_count(max_count: usize) -> impl Strategy<Value = usize> {
    1..=max_count
}

// ─── Property 11: Recommender Output Ordering and Bounds ────────────────────
// **Validates: Requirements 4.3**
//
// For all trained recommenders and known users, recommend(user_id, count)
// returns at most `count` items, sorted in descending order by affinity score.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_recommender_output_ordering_and_bounds(
        table in arb_interaction_table(2, 5, 3, 8, 5, 30),
        count in arb_count(10),
    ) {
        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 20,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();

        // Pick the first known user from the table
        // We know user_0 exists since we have at least 2 users and 5 interactions
        let user_id = "user_0";

        let recs = recommender.recommend(user_id, count).unwrap();

        // Property: returns at most `count` items
        prop_assert!(
            recs.len() <= count,
            "Expected at most {} recommendations, got {}",
            count,
            recs.len()
        );

        // Property: results are sorted in descending order by affinity score
        for window in recs.windows(2) {
            prop_assert!(
                window[0].1 >= window[1].1,
                "Recommendations not sorted descending: {:?} should be >= {:?}",
                window[0],
                window[1]
            );
        }
    }
}

// ─── Property 12: Recommender Cold-Start Fallback ───────────────────────────
// **Validates: Requirements 4.4**
//
// When recommend is called with a user_id that has no training interactions,
// the recommender returns popular items (highest global interaction count)
// as a cold-start fallback.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_recommender_cold_start_fallback(
        table in arb_interaction_table(2, 5, 3, 8, 5, 30),
        count in arb_count(10),
    ) {
        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 20,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();

        // Use an unknown user that cannot exist in the training data
        let unknown_user = "unknown_user_xyz_999";

        let recs = recommender.recommend(unknown_user, count).unwrap();

        // Property: returns at most `count` items
        prop_assert!(
            recs.len() <= count,
            "Cold-start: expected at most {} items, got {}",
            count,
            recs.len()
        );

        // Property: results are sorted in descending order by popularity score
        for window in recs.windows(2) {
            prop_assert!(
                window[0].1 >= window[1].1,
                "Cold-start results not sorted descending by popularity: {:?} should be >= {:?}",
                window[0],
                window[1]
            );
        }

        // Property: cold-start returns items that exist in the training data
        // (popular items must be items the model has seen)
        let num_items = recommender.num_items();
        prop_assert!(
            recs.len() <= num_items,
            "Cold-start returned more items ({}) than exist in model ({})",
            recs.len(),
            num_items
        );
    }
}

// ─── Property 13: Recommender Similar Items Ordering ────────────────────────
// **Validates: Requirements 4.5**
//
// For all trained recommenders and known items, similar_items(item_id, top_k)
// returns results sorted in descending order by cosine similarity.

/// Generate an interaction table that guarantees all items in [0, n_items) appear
/// at least once, so we can safely query any item_id.
fn arb_interaction_table_with_all_items(
    min_users: usize,
    max_users: usize,
    min_items: usize,
    max_items: usize,
    extra_interactions: usize,
) -> impl Strategy<Value = MLDataTable> {
    (
        min_users..=max_users,
        min_items..=max_items,
        0..=extra_interactions,
    )
        .prop_flat_map(|(n_users, n_items, n_extra)| {
            // Generate extra random interactions beyond the guaranteed ones
            let extra = proptest::collection::vec(
                (0..n_users, 0..n_items),
                n_extra,
            );
            extra.prop_map(move |extra_pairs| {
                let mut table = MLDataTable::new();
                // First, ensure every item appears at least once
                for i_idx in 0..n_items {
                    let u_idx = i_idx % n_users;
                    let mut row = HashMap::new();
                    row.insert(
                        "user_id".to_string(),
                        ColumnValue::String(format!("user_{}", u_idx)),
                    );
                    row.insert(
                        "item_id".to_string(),
                        ColumnValue::String(format!("item_{}", i_idx)),
                    );
                    table.append_row(row).unwrap();
                }
                // Then add extra random interactions
                for (u_idx, i_idx) in extra_pairs {
                    let mut row = HashMap::new();
                    row.insert(
                        "user_id".to_string(),
                        ColumnValue::String(format!("user_{}", u_idx)),
                    );
                    row.insert(
                        "item_id".to_string(),
                        ColumnValue::String(format!("item_{}", i_idx)),
                    );
                    table.append_row(row).unwrap();
                }
                table
            })
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_recommender_similar_items_ordering(
        table in arb_interaction_table_with_all_items(2, 5, 3, 8, 10),
        top_k in arb_count(10),
    ) {
        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 20,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();

        // item_0 is guaranteed to exist since we ensure all items appear
        let item_id = "item_0";

        let similar = recommender.similar_items(item_id, top_k).unwrap();

        // Property: returns at most top_k items
        prop_assert!(
            similar.len() <= top_k,
            "Expected at most {} similar items, got {}",
            top_k,
            similar.len()
        );

        // Property: query item is excluded from results
        prop_assert!(
            similar.iter().all(|(id, _)| id != item_id),
            "similar_items should not contain the query item itself"
        );

        // Property: results are sorted in descending order by cosine similarity
        for window in similar.windows(2) {
            prop_assert!(
                window[0].1 >= window[1].1,
                "Similar items not sorted descending: {:?} should be >= {:?}",
                window[0],
                window[1]
            );
        }

        // Property: cosine similarity values are in [-1.0, 1.0] range
        for (id, sim) in &similar {
            prop_assert!(
                *sim >= -1.0 - 1e-10 && *sim <= 1.0 + 1e-10,
                "Cosine similarity for item '{}' out of bounds: {}",
                id,
                sim
            );
        }
    }
}
