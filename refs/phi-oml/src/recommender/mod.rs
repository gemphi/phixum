//! Recommendation engine — collaborative filtering with matrix factorization.
//!
//! This module provides `MLRecommender`, a collaborative filtering model that
//! learns user-item affinity from interaction data and produces ranked item
//! recommendations with cold-start fallback support.
//!
//! # Algorithm
//!
//! The recommender uses Stochastic Gradient Descent (SGD) matrix factorization
//! to decompose the user-item interaction matrix into low-rank user and item
//! latent factor matrices. Predicted affinity is computed as the dot product
//! of user and item factor vectors.
//!
//! # Cold-Start Fallback
//!
//! When a user has no training interactions, the recommender returns the most
//! popular items (by global interaction count) as a fallback.

use std::collections::HashMap;

use crate::error::PhiMlError;
use crate::tabular::data_table::MLDataTable;
use crate::tabular::types::Column;

/// Configuration for the recommendation engine.
///
/// Controls the matrix factorization hyperparameters including latent factor
/// dimensionality, learning rate, regularization strength, and iteration count.
#[derive(Debug, Clone)]
pub struct RecommenderConfig {
    /// Number of latent factors for user/item embeddings.
    pub latent_factors: usize,
    /// SGD learning rate.
    pub learning_rate: f64,
    /// L2 regularization coefficient.
    pub regularization: f64,
    /// Number of SGD iterations over the interaction data.
    pub iterations: usize,
}

impl Default for RecommenderConfig {
    fn default() -> Self {
        Self {
            latent_factors: 50,
            learning_rate: 0.01,
            regularization: 0.02,
            iterations: 100,
        }
    }
}

/// Collaborative filtering recommendation engine using matrix factorization.
///
/// Learns user-item affinity from interaction data via SGD-based matrix
/// factorization and produces ranked item recommendations. Supports cold-start
/// fallback using item popularity.
///
/// # Examples
///
/// ```
/// use phi_oml::recommender::{MLRecommender, RecommenderConfig};
/// use phi_oml::tabular::{MLDataTable, ColumnValue};
/// use std::collections::HashMap;
///
/// let mut table = MLDataTable::new();
/// for (user, item) in &[("u1", "i1"), ("u1", "i2"), ("u2", "i1"), ("u2", "i3")] {
///     let mut row = HashMap::new();
///     row.insert("user_id".to_string(), ColumnValue::String(user.to_string()));
///     row.insert("item_id".to_string(), ColumnValue::String(item.to_string()));
///     table.append_row(row).unwrap();
/// }
///
/// let config = RecommenderConfig { iterations: 10, ..Default::default() };
/// let recommender = MLRecommender::train(&table, config).unwrap();
/// let recs = recommender.recommend("u1", 2).unwrap();
/// assert!(recs.len() <= 2);
/// ```
#[derive(Debug)]
pub struct MLRecommender {
    /// User latent factor matrix: [num_users, latent_factors].
    user_factors: Vec<Vec<f64>>,
    /// Item latent factor matrix: [num_items, latent_factors].
    item_factors: Vec<Vec<f64>>,
    /// Mapping from user_id string to internal index.
    user_index: HashMap<String, usize>,
    /// Mapping from item_id string to internal index.
    item_index: HashMap<String, usize>,
    /// Items sorted by popularity (interaction count), descending.
    item_popularity: Vec<(String, usize)>,
    /// Configuration used for training.
    config: RecommenderConfig,
}

impl MLRecommender {
    /// Trains a recommender model from user-item interaction data.
    ///
    /// The input `MLDataTable` must contain at least `user_id` and `item_id`
    /// columns (both String type). An optional `rating` column (Float64) can
    /// provide explicit ratings; if absent, implicit feedback of 1.0 is assumed.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::MissingColumn`] if `user_id` or `item_id` columns
    /// are not present in the data table.
    pub fn train(data: &MLDataTable, config: RecommenderConfig) -> Result<Self, PhiMlError> {
        // 1. Validate required columns exist
        let user_col = data.column("user_id").ok_or_else(|| PhiMlError::MissingColumn {
            operation: "MLRecommender::train".to_string(),
            column: "user_id".to_string(),
        })?;

        let item_col = data.column("item_id").ok_or_else(|| PhiMlError::MissingColumn {
            operation: "MLRecommender::train".to_string(),
            column: "item_id".to_string(),
        })?;

        // Extract string values from columns
        let user_ids = extract_string_column(user_col, "user_id")?;
        let item_ids = extract_string_column(item_col, "item_id")?;

        // Extract optional rating column
        let ratings: Vec<f64> = if let Some(rating_col) = data.column("rating") {
            extract_float_column(rating_col)?
        } else {
            vec![1.0; data.row_count()]
        };

        // 2. Build user/item index mappings
        let mut user_index: HashMap<String, usize> = HashMap::new();
        let mut item_index: HashMap<String, usize> = HashMap::new();

        for uid in &user_ids {
            let len = user_index.len();
            user_index.entry(uid.clone()).or_insert(len);
        }

        for iid in &item_ids {
            let len = item_index.len();
            item_index.entry(iid.clone()).or_insert(len);
        }

        let num_users = user_index.len();
        let num_items = item_index.len();
        let k = config.latent_factors;

        // 3. Initialize latent factor matrices with small random values
        let mut user_factors = initialize_factors(num_users, k, 42);
        let mut item_factors = initialize_factors(num_items, k, 137);

        // 4. Build interaction list: (user_idx, item_idx, rating)
        let interactions: Vec<(usize, usize, f64)> = user_ids
            .iter()
            .zip(item_ids.iter())
            .zip(ratings.iter())
            .map(|((uid, iid), &r)| (user_index[uid], item_index[iid], r))
            .collect();

        // 5. Run SGD matrix factorization
        let lr = config.learning_rate;
        let reg = config.regularization;

        for _ in 0..config.iterations {
            for &(u, i, rating) in &interactions {
                // Compute prediction: dot product of user and item factors
                let prediction: f64 = user_factors[u]
                    .iter()
                    .zip(item_factors[i].iter())
                    .map(|(a, b)| a * b)
                    .sum();

                let error = rating - prediction;

                // Update factors with gradient descent
                for f in 0..k {
                    let uf = user_factors[u][f];
                    let if_ = item_factors[i][f];

                    user_factors[u][f] += lr * (error * if_ - reg * uf);
                    item_factors[i][f] += lr * (error * uf - reg * if_);
                }
            }
        }

        // 6. Compute item popularity for cold-start fallback
        let mut item_counts: HashMap<String, usize> = HashMap::new();
        for iid in &item_ids {
            *item_counts.entry(iid.clone()).or_insert(0) += 1;
        }

        let mut item_popularity: Vec<(String, usize)> = item_counts.into_iter().collect();
        item_popularity.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        Ok(Self {
            user_factors,
            item_factors,
            user_index,
            item_index,
            item_popularity,
            config,
        })
    }

    /// Returns ranked item recommendations for a given user.
    ///
    /// If the user is known (has training interactions), returns items ranked by
    /// predicted affinity score (dot product of latent factors) in descending order.
    ///
    /// If the user is unknown (cold-start), returns the most popular items by
    /// global interaction count.
    ///
    /// # Arguments
    ///
    /// * `user_id` — The user identifier to generate recommendations for.
    /// * `count` — Maximum number of items to return.
    ///
    /// # Returns
    ///
    /// A vector of `(item_id, score)` pairs sorted by descending score.
    pub fn recommend(&self, user_id: &str, count: usize) -> Result<Vec<(String, f64)>, PhiMlError> {
        match self.user_index.get(user_id) {
            Some(&user_idx) => {
                // Known user: compute affinity scores for all items
                let user_vec = &self.user_factors[user_idx];

                let mut scores: Vec<(String, f64)> = self
                    .item_index
                    .iter()
                    .map(|(item_id, &item_idx)| {
                        let score: f64 = user_vec
                            .iter()
                            .zip(self.item_factors[item_idx].iter())
                            .map(|(a, b)| a * b)
                            .sum();
                        (item_id.clone(), score)
                    })
                    .collect();

                // Sort by descending score, then by item_id for stability
                scores.sort_by(|a, b| {
                    b.1.partial_cmp(&a.1)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then_with(|| a.0.cmp(&b.0))
                });

                scores.truncate(count);
                Ok(scores)
            }
            None => {
                // Cold-start fallback: return popular items
                let results: Vec<(String, f64)> = self
                    .item_popularity
                    .iter()
                    .take(count)
                    .map(|(item_id, pop_count)| (item_id.clone(), *pop_count as f64))
                    .collect();
                Ok(results)
            }
        }
    }

    /// Returns the most similar items to a given item based on latent factor
    /// cosine similarity.
    ///
    /// # Arguments
    ///
    /// * `item_id` — The item identifier to find similar items for.
    /// * `top_k` — Maximum number of similar items to return.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::MissingColumn`] if the item_id is not found in
    /// the trained model.
    ///
    /// # Returns
    ///
    /// A vector of `(item_id, similarity)` pairs sorted by descending cosine
    /// similarity. The query item itself is excluded from results.
    pub fn similar_items(
        &self,
        item_id: &str,
        top_k: usize,
    ) -> Result<Vec<(String, f64)>, PhiMlError> {
        let &query_idx = self.item_index.get(item_id).ok_or_else(|| {
            PhiMlError::MissingColumn {
                operation: "MLRecommender::similar_items".to_string(),
                column: format!("item_id '{}'", item_id),
            }
        })?;

        let query_vec = &self.item_factors[query_idx];
        let query_norm = vector_norm(query_vec);

        // Avoid division by zero for zero-norm vectors
        if query_norm == 0.0 {
            return Ok(Vec::new());
        }

        let mut similarities: Vec<(String, f64)> = self
            .item_index
            .iter()
            .filter(|(id, _)| id.as_str() != item_id)
            .map(|(id, &idx)| {
                let item_vec = &self.item_factors[idx];
                let sim = cosine_similarity(query_vec, item_vec, query_norm);
                (id.clone(), sim)
            })
            .collect();

        // Sort by descending similarity, then by item_id for stability
        similarities.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        similarities.truncate(top_k);
        Ok(similarities)
    }

    /// Returns the number of unique users in the trained model.
    pub fn num_users(&self) -> usize {
        self.user_index.len()
    }

    /// Returns the number of unique items in the trained model.
    pub fn num_items(&self) -> usize {
        self.item_index.len()
    }

    /// Returns the configuration used for training.
    pub fn config(&self) -> &RecommenderConfig {
        &self.config
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Extracts string values from a Column, returning an error if the column
/// is not of String type.
fn extract_string_column(col: &Column, col_name: &str) -> Result<Vec<String>, PhiMlError> {
    match col {
        Column::String(values) => Ok(values.clone()),
        _ => Err(PhiMlError::TypeMismatch {
            column: col_name.to_string(),
            expected: "String".to_string(),
            actual: format!("{:?}", col.column_type()),
        }),
    }
}

/// Extracts float values from a Column, converting Int64 to f64 if needed.
fn extract_float_column(col: &Column) -> Result<Vec<f64>, PhiMlError> {
    match col {
        Column::Float64(values) => Ok(values.clone()),
        Column::Int64(values) => Ok(values.iter().map(|&v| v as f64).collect()),
        _ => Err(PhiMlError::TypeMismatch {
            column: "rating".to_string(),
            expected: "Float64 or Int64".to_string(),
            actual: format!("{:?}", col.column_type()),
        }),
    }
}

/// Initializes a factor matrix with small pseudo-random values using xorshift64.
///
/// Values are initialized in the range [-0.01, 0.01] to break symmetry while
/// keeping initial predictions near zero.
fn initialize_factors(num_entities: usize, latent_factors: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut state = if seed == 0 { 1 } else { seed };
    let mut factors = Vec::with_capacity(num_entities);

    for _ in 0..num_entities {
        let mut row = Vec::with_capacity(latent_factors);
        for _ in 0..latent_factors {
            state = xorshift64(state);
            // Map to [-0.01, 0.01]
            let val = ((state as f64) / (u64::MAX as f64)) * 0.02 - 0.01;
            row.push(val);
        }
        factors.push(row);
    }

    factors
}

/// Simple xorshift64 PRNG for deterministic initialization.
fn xorshift64(mut state: u64) -> u64 {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}

/// Computes the L2 norm of a vector.
fn vector_norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// Computes cosine similarity between two vectors, given the pre-computed norm
/// of the first vector.
fn cosine_similarity(a: &[f64], b: &[f64], a_norm: f64) -> f64 {
    let b_norm = vector_norm(b);
    if b_norm == 0.0 {
        return 0.0;
    }

    let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    dot / (a_norm * b_norm)
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabular::ColumnValue;

    /// Helper to build a simple interaction table.
    fn make_interaction_table(interactions: &[(&str, &str)]) -> MLDataTable {
        let mut table = MLDataTable::new();
        for (user, item) in interactions {
            let mut row = HashMap::new();
            row.insert("user_id".to_string(), ColumnValue::String(user.to_string()));
            row.insert("item_id".to_string(), ColumnValue::String(item.to_string()));
            table.append_row(row).unwrap();
        }
        table
    }

    /// Helper to build an interaction table with ratings.
    fn make_rated_table(interactions: &[(&str, &str, f64)]) -> MLDataTable {
        let mut table = MLDataTable::new();
        for (user, item, rating) in interactions {
            let mut row = HashMap::new();
            row.insert("user_id".to_string(), ColumnValue::String(user.to_string()));
            row.insert("item_id".to_string(), ColumnValue::String(item.to_string()));
            row.insert("rating".to_string(), ColumnValue::Float64(*rating));
            table.append_row(row).unwrap();
        }
        table
    }

    #[test]
    fn test_train_basic() {
        let table = make_interaction_table(&[
            ("u1", "i1"),
            ("u1", "i2"),
            ("u2", "i1"),
            ("u2", "i3"),
            ("u3", "i2"),
            ("u3", "i3"),
        ]);

        let config = RecommenderConfig {
            latent_factors: 10,
            iterations: 50,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        assert_eq!(recommender.num_users(), 3);
        assert_eq!(recommender.num_items(), 3);
    }

    #[test]
    fn test_train_missing_user_id_column() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("item_id".to_string(), ColumnValue::String("i1".to_string()));
        row.insert("other".to_string(), ColumnValue::String("x".to_string()));
        table.append_row(row).unwrap();

        let result = MLRecommender::train(&table, RecommenderConfig::default());
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "user_id");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_train_missing_item_id_column() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("user_id".to_string(), ColumnValue::String("u1".to_string()));
        row.insert("other".to_string(), ColumnValue::String("x".to_string()));
        table.append_row(row).unwrap();

        let result = MLRecommender::train(&table, RecommenderConfig::default());
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "item_id");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_recommend_known_user() {
        let table = make_interaction_table(&[
            ("u1", "i1"),
            ("u1", "i2"),
            ("u2", "i1"),
            ("u2", "i3"),
        ]);

        let config = RecommenderConfig {
            latent_factors: 10,
            iterations: 50,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let recs = recommender.recommend("u1", 3).unwrap();

        // Should return at most 3 items (there are only 3 total)
        assert!(recs.len() <= 3);
        // Results should be sorted by descending score
        for window in recs.windows(2) {
            assert!(window[0].1 >= window[1].1);
        }
    }

    #[test]
    fn test_recommend_count_limit() {
        let table = make_interaction_table(&[
            ("u1", "i1"),
            ("u1", "i2"),
            ("u1", "i3"),
            ("u1", "i4"),
            ("u1", "i5"),
        ]);

        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 20,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let recs = recommender.recommend("u1", 2).unwrap();
        assert!(recs.len() <= 2);
    }

    #[test]
    fn test_recommend_cold_start_fallback() {
        let table = make_interaction_table(&[
            ("u1", "i1"),
            ("u1", "i2"),
            ("u2", "i1"),
            ("u2", "i1"), // i1 has 3 interactions, i2 has 1
            ("u3", "i1"),
        ]);

        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 20,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();

        // Unknown user should get popular items
        let recs = recommender.recommend("unknown_user", 2).unwrap();
        assert!(!recs.is_empty());
        // Most popular item (i1 with 3 interactions) should be first
        assert_eq!(recs[0].0, "i1");
    }

    #[test]
    fn test_similar_items_basic() {
        let table = make_interaction_table(&[
            ("u1", "i1"),
            ("u1", "i2"),
            ("u2", "i1"),
            ("u2", "i2"),
            ("u3", "i3"),
        ]);

        let config = RecommenderConfig {
            latent_factors: 10,
            iterations: 50,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let similar = recommender.similar_items("i1", 2).unwrap();

        // Should return at most 2 items (excluding i1 itself)
        assert!(similar.len() <= 2);
        // Should not contain the query item
        assert!(similar.iter().all(|(id, _)| id != "i1"));
        // Results should be sorted by descending similarity
        for window in similar.windows(2) {
            assert!(window[0].1 >= window[1].1);
        }
    }

    #[test]
    fn test_similar_items_unknown_item() {
        let table = make_interaction_table(&[("u1", "i1"), ("u2", "i2")]);

        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 10,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let result = recommender.similar_items("nonexistent", 5);
        assert!(result.is_err());
    }

    #[test]
    fn test_similar_items_cosine_bounds() {
        let table = make_interaction_table(&[
            ("u1", "i1"),
            ("u1", "i2"),
            ("u2", "i2"),
            ("u2", "i3"),
            ("u3", "i1"),
            ("u3", "i3"),
        ]);

        let config = RecommenderConfig {
            latent_factors: 10,
            iterations: 100,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let similar = recommender.similar_items("i1", 5).unwrap();

        // Cosine similarity should be in [-1.0, 1.0]
        for (_, sim) in &similar {
            assert!(*sim >= -1.0 - 1e-10 && *sim <= 1.0 + 1e-10);
        }
    }

    #[test]
    fn test_train_with_ratings() {
        let table = make_rated_table(&[
            ("u1", "i1", 5.0),
            ("u1", "i2", 3.0),
            ("u2", "i1", 4.0),
            ("u2", "i3", 2.0),
        ]);

        let config = RecommenderConfig {
            latent_factors: 10,
            iterations: 100,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let recs = recommender.recommend("u1", 3).unwrap();
        assert!(!recs.is_empty());
    }

    #[test]
    fn test_recommend_empty_count() {
        let table = make_interaction_table(&[("u1", "i1"), ("u2", "i2")]);

        let config = RecommenderConfig {
            latent_factors: 5,
            iterations: 10,
            ..Default::default()
        };

        let recommender = MLRecommender::train(&table, config).unwrap();
        let recs = recommender.recommend("u1", 0).unwrap();
        assert!(recs.is_empty());
    }

    #[test]
    fn test_config_defaults() {
        let config = RecommenderConfig::default();
        assert_eq!(config.latent_factors, 50);
        assert_eq!(config.learning_rate, 0.01);
        assert_eq!(config.regularization, 0.02);
        assert_eq!(config.iterations, 100);
    }
}
