//! Property-based tests for MLDataTable.
//!
//! Feature: phi-ml-apple-task-apis, Task 2.4: Write property tests for MLDataTable
//!
//! **Validates: Requirements 1.3, 1.4, 1.5, 1.6**

use std::collections::HashMap;

use phi_oml::tabular::{ColumnType, ColumnValue, MLDataTable};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a valid column name (alphabetic, 1-8 chars, no special chars).
fn arb_column_name() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,7}".prop_filter("non-empty", |s| !s.is_empty())
}

/// Generate a set of 1-5 unique column names.
fn arb_column_names(min: usize, max: usize) -> impl Strategy<Value = Vec<String>> {
    proptest::collection::hash_set(arb_column_name(), min..=max)
        .prop_map(|set| {
            let mut names: Vec<String> = set.into_iter().collect();
            names.sort();
            names
        })
}

/// Column type discriminant (excluding Categorical for CSV round-trip simplicity).
#[derive(Debug, Clone, Copy)]
enum SimpleColumnType {
    Float64,
    Int64,
    Str,
}

/// Generate a simple column type.
fn arb_simple_column_type() -> impl Strategy<Value = SimpleColumnType> {
    prop_oneof![
        Just(SimpleColumnType::Float64),
        Just(SimpleColumnType::Int64),
        Just(SimpleColumnType::Str),
    ]
}

/// Generate a ColumnValue for a given simple type.
/// For Float64: use values with limited decimal places to ensure CSV round-trip fidelity.
/// For Int64: use bounded integers.
/// For Str: use simple alphabetic strings (no commas, quotes, or newlines for CSV safety).
fn arb_column_value(col_type: SimpleColumnType) -> BoxedStrategy<ColumnValue> {
    match col_type {
        SimpleColumnType::Float64 => {
            // Use integers divided by 10 to get clean decimals that round-trip through CSV
            (-10000i64..10000i64)
                .prop_map(|v| ColumnValue::Float64(v as f64 / 10.0))
                .boxed()
        }
        SimpleColumnType::Int64 => {
            (-10000i64..10000i64)
                .prop_map(ColumnValue::Int64)
                .boxed()
        }
        SimpleColumnType::Str => {
            "[a-zA-Z]{1,10}"
                .prop_map(|s| ColumnValue::String(s))
                .boxed()
        }
    }
}

/// Schema definition: list of (column_name, column_type) pairs.
type Schema = Vec<(String, SimpleColumnType)>;

/// Generate a schema with 1-4 columns.
fn arb_schema() -> impl Strategy<Value = Schema> {
    arb_column_names(1, 4).prop_flat_map(|names| {
        let len = names.len();
        proptest::collection::vec(arb_simple_column_type(), len).prop_map(move |types| {
            names.iter().cloned().zip(types.into_iter()).collect()
        })
    })
}

/// Generate a row of ColumnValues matching a given schema.
fn arb_row(schema: &Schema) -> BoxedStrategy<HashMap<String, ColumnValue>> {
    let strategies: Vec<_> = schema
        .iter()
        .map(|(name, col_type)| {
            let name = name.clone();
            arb_column_value(*col_type).prop_map(move |val| (name.clone(), val))
        })
        .collect();

    strategies
        .into_iter()
        .fold(
            Just(HashMap::new()).boxed(),
            |acc, strat| {
                (acc, strat)
                    .prop_map(|(mut map, (k, v))| {
                        map.insert(k, v);
                        map
                    })
                    .boxed()
            },
        )
}

/// Generate an MLDataTable with a random schema and 1-10 rows.
fn arb_data_table() -> impl Strategy<Value = MLDataTable> {
    arb_schema().prop_flat_map(|schema| {
        let row_count = 1usize..=10;
        (Just(schema.clone()), row_count).prop_flat_map(move |(schema, n_rows)| {
            let schema_for_rows = schema.clone();
            proptest::collection::vec(arb_row(&schema_for_rows), n_rows).prop_map(
                move |rows| {
                    let mut table = MLDataTable::new();
                    for row in rows {
                        table.append_row(row).unwrap();
                    }
                    table
                },
            )
        })
    })
}

/// Generate an MLDataTable that only has Int64 and String columns (no Float64)
/// to ensure perfect CSV round-trip without floating point formatting issues.
fn arb_data_table_csv_safe() -> impl Strategy<Value = MLDataTable> {
    arb_column_names(1, 4).prop_flat_map(|names| {
        let len = names.len();
        // Use only Int64 and String for CSV round-trip safety
        proptest::collection::vec(
            prop_oneof![Just(SimpleColumnType::Int64), Just(SimpleColumnType::Str)],
            len,
        )
        .prop_map(move |types| {
            names.iter().cloned().zip(types.into_iter()).collect::<Schema>()
        })
    }).prop_flat_map(|schema| {
        let row_count = 1usize..=10;
        (Just(schema.clone()), row_count).prop_flat_map(move |(schema, n_rows)| {
            let schema_for_rows = schema.clone();
            proptest::collection::vec(arb_row(&schema_for_rows), n_rows).prop_map(
                move |rows| {
                    let mut table = MLDataTable::new();
                    for row in rows {
                        table.append_row(row).unwrap();
                    }
                    table
                },
            )
        })
    })
}

// ─── Property 1: CSV Round-Trip ─────────────────────────────────────────────
// **Validates: Requirements 1.6**
//
// For all valid MLDataTable instances (with Int64 and String columns),
// serializing to CSV then parsing back produces an identical table.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_csv_round_trip(table in arb_data_table_csv_safe()) {
        let csv_str = table.to_csv().unwrap();
        let restored = MLDataTable::from_csv_str(&csv_str).unwrap();

        // Same row count
        prop_assert_eq!(restored.row_count(), table.row_count());

        // Same column names (sorted)
        let mut orig_names = table.column_names().to_vec();
        orig_names.sort();
        let mut restored_names = restored.column_names().to_vec();
        restored_names.sort();
        prop_assert_eq!(&orig_names, &restored_names);

        // Same column types
        for name in &orig_names {
            prop_assert_eq!(
                restored.column_type(name),
                table.column_type(name),
                "Column type mismatch for '{}'", name
            );
        }

        // Same column data
        for name in &orig_names {
            prop_assert_eq!(
                restored.column(name),
                table.column(name),
                "Column data mismatch for '{}'", name
            );
        }
    }
}

// ─── Property 2: Random Split Preserves Rows ────────────────────────────────
// **Validates: Requirements 1.4**
//
// For all valid MLDataTable instances and valid ratios:
// - The combined row count of both splits equals the original row count
// - The split is deterministic given the same seed

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_random_split_preserves_rows(
        table in arb_data_table(),
        ratio in 0.0f64..=1.0f64,
        seed in any::<u64>(),
    ) {
        let (a, b) = table.random_split(ratio, seed).unwrap();

        // Combined row count equals original
        prop_assert_eq!(
            a.row_count() + b.row_count(),
            table.row_count(),
            "Split row counts don't sum to original: {} + {} != {}",
            a.row_count(), b.row_count(), table.row_count()
        );

        // Both splits have the same column schema as original
        let mut orig_names = table.column_names().to_vec();
        orig_names.sort();
        let mut a_names = a.column_names().to_vec();
        a_names.sort();
        let mut b_names = b.column_names().to_vec();
        b_names.sort();
        prop_assert_eq!(&a_names, &orig_names);
        prop_assert_eq!(&b_names, &orig_names);
    }

    #[test]
    fn prop_random_split_deterministic(
        table in arb_data_table(),
        ratio in 0.0f64..=1.0f64,
        seed in any::<u64>(),
    ) {
        let (a1, b1) = table.random_split(ratio, seed).unwrap();
        let (a2, b2) = table.random_split(ratio, seed).unwrap();

        // Same seed produces identical splits
        prop_assert_eq!(&a1, &a2, "First split not deterministic");
        prop_assert_eq!(&b1, &b2, "Second split not deterministic");
    }
}

// ─── Property 3: Immutable Operations ───────────────────────────────────────
// **Validates: Requirements 1.5**
//
// For all valid MLDataTable instances, filter/select_columns/drop_columns
// do not mutate the original table.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_filter_does_not_mutate_original(table in arb_data_table()) {
        let original_row_count = table.row_count();
        let original_col_names = table.column_names().to_vec();

        // Pick the first column to filter on
        let col_name = &original_col_names[0];

        // Apply a filter (always-true predicate to ensure it works)
        let _filtered = table.filter(col_name, |_| true).unwrap();

        // Original unchanged
        prop_assert_eq!(table.row_count(), original_row_count);
        prop_assert_eq!(table.column_names(), &original_col_names[..]);
    }

    #[test]
    fn prop_select_columns_does_not_mutate_original(table in arb_data_table()) {
        let original_row_count = table.row_count();
        let original_col_names = table.column_names().to_vec();
        let original_col_count = original_col_names.len();

        // Select just the first column
        let cols_to_select: Vec<&str> = vec![original_col_names[0].as_str()];
        let _selected = table.select_columns(&cols_to_select).unwrap();

        // Original unchanged
        prop_assert_eq!(table.row_count(), original_row_count);
        prop_assert_eq!(table.column_names().len(), original_col_count);
    }

    #[test]
    fn prop_drop_columns_does_not_mutate_original(table in arb_data_table()) {
        let original_row_count = table.row_count();
        let original_col_names = table.column_names().to_vec();
        let original_col_count = original_col_names.len();

        // Drop the first column
        let cols_to_drop: Vec<&str> = vec![original_col_names[0].as_str()];
        let _dropped = table.drop_columns(&cols_to_drop).unwrap();

        // Original unchanged
        prop_assert_eq!(table.row_count(), original_row_count);
        prop_assert_eq!(table.column_names().len(), original_col_count);
    }
}

// ─── Property 4: Type Mismatch Rejection ────────────────────────────────────
// **Validates: Requirements 1.3**
//
// For all valid MLDataTable instances with at least one row, appending a row
// with a mismatched type for a column returns an error containing the column name.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_type_mismatch_returns_error_with_column_name(table in arb_data_table()) {
        // Pick the first column and determine its type
        let col_names = table.column_names().to_vec();
        let first_col = &col_names[0];
        let col_type = table.column_type(first_col).unwrap();

        // Create a mismatched value for that column
        let mismatched_value = match col_type {
            ColumnType::Float64 => ColumnValue::String("wrong".to_string()),
            ColumnType::Int64 => ColumnValue::Float64(99.9),
            ColumnType::String => ColumnValue::Int64(42),
            ColumnType::Categorical(_) => ColumnValue::String("wrong".to_string()),
        };

        // Build a row with correct types for all columns except the first
        let mut row = HashMap::new();
        for name in &col_names {
            if name == first_col {
                row.insert(name.clone(), mismatched_value.clone());
            } else {
                // Use a compatible value based on the column type
                let compatible = match table.column_type(name).unwrap() {
                    ColumnType::Float64 => ColumnValue::Float64(0.0),
                    ColumnType::Int64 => ColumnValue::Int64(0),
                    ColumnType::String => ColumnValue::String("x".to_string()),
                    ColumnType::Categorical(_) => ColumnValue::Categorical(0),
                };
                row.insert(name.clone(), compatible);
            }
        }

        // Clone the table so we can attempt mutation
        let mut table_clone = table.clone();
        let result = table_clone.append_row(row);

        // Should be an error
        prop_assert!(result.is_err(), "Expected type mismatch error but got Ok");

        // Error should mention the column name
        let err = result.unwrap_err();
        let err_str = format!("{}", err);
        prop_assert!(
            err_str.contains(first_col),
            "Error '{}' does not contain column name '{}'",
            err_str, first_col
        );
    }
}
