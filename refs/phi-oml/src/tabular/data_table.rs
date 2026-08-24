//! MLDataTable — columnar in-memory data table for tabular ML tasks.
//!
//! Provides typed column storage, row append with type-checking, CSV I/O,
//! and schema inspection methods.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::PhiMlError;

use super::types::{Column, ColumnType, ColumnValue};

/// Columnar in-memory data table for tabular ML tasks.
///
/// Stores named, typed columns and supports row-level append operations with
/// automatic schema inference on first insert and strict type-checking on
/// subsequent inserts.
///
/// # Examples
///
/// ```
/// use std::collections::HashMap;
/// use phi_oml::tabular::{MLDataTable, ColumnValue};
///
/// let mut table = MLDataTable::new();
///
/// // First append defines the schema
/// let mut row = HashMap::new();
/// row.insert("age".to_string(), ColumnValue::Int64(30));
/// row.insert("name".to_string(), ColumnValue::String("Alice".to_string()));
/// table.append_row(row).unwrap();
///
/// assert_eq!(table.row_count(), 1);
/// assert_eq!(table.column_names(), &["age", "name"]);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MLDataTable {
    /// Column data keyed by column name.
    columns: HashMap<String, Column>,
    /// Ordered list of column names preserving insertion order.
    column_order: Vec<String>,
    /// Number of rows in the table.
    row_count: usize,
}

impl MLDataTable {
    /// Creates a new empty `MLDataTable` with no columns or rows.
    ///
    /// The schema is defined implicitly by the first call to [`append_row`].
    pub fn new() -> Self {
        Self {
            columns: HashMap::new(),
            column_order: Vec::new(),
            row_count: 0,
        }
    }

    /// Returns the number of rows in the table.
    pub fn row_count(&self) -> usize {
        self.row_count
    }

    /// Returns the ordered list of column names.
    pub fn column_names(&self) -> &[String] {
        &self.column_order
    }

    /// Returns the type of the named column, or `None` if the column does not exist.
    pub fn column_type(&self, name: &str) -> Option<ColumnType> {
        self.columns.get(name).map(|col| col.column_type())
    }

    /// Returns a reference to the underlying column data, if it exists.
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.get(name)
    }

    /// Returns a reference to the columns map.
    pub fn columns(&self) -> &HashMap<String, Column> {
        &self.columns
    }

    /// Returns the column order vector.
    pub fn column_order(&self) -> &[String] {
        &self.column_order
    }

    /// Parses a CSV file and returns an `MLDataTable` with inferred column types.
    ///
    /// The first row is treated as column headers. Column types are inferred by
    /// attempting to parse all values in a column: if all values parse as `f64`,
    /// the column is `Float64`; if all values parse as `i64`, the column is `Int64`;
    /// otherwise the column is `String`.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::Io`] if the file cannot be read.
    /// Returns [`PhiMlError::Config`] if the CSV has no header row or is empty.
    pub fn from_csv(path: &Path) -> Result<Self, PhiMlError> {
        let content = std::fs::read_to_string(path).map_err(|source| PhiMlError::Io {
            operation: "MLDataTable::from_csv".to_string(),
            source,
        })?;

        Self::from_csv_str(&content)
    }

    /// Parses CSV content from a string (used internally and for testing).
    pub fn from_csv_str(content: &str) -> Result<Self, PhiMlError> {
        let mut lines = content.lines().peekable();

        // Parse header row
        let header_line = lines.next().ok_or_else(|| PhiMlError::Config {
            operation: "MLDataTable::from_csv".to_string(),
            message: "CSV file is empty (no header row)".to_string(),
        })?;

        let headers = parse_csv_line(header_line);
        if headers.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLDataTable::from_csv".to_string(),
                message: "CSV header row contains no columns".to_string(),
            });
        }

        // Parse all data rows as raw strings
        let mut raw_columns: Vec<Vec<String>> = vec![Vec::new(); headers.len()];
        let mut row_count = 0;

        for line in lines {
            // Skip empty lines
            if line.trim().is_empty() {
                continue;
            }
            let fields = parse_csv_line(line);
            // Pad or truncate fields to match header count
            for (col_idx, col_data) in raw_columns.iter_mut().enumerate() {
                if col_idx < fields.len() {
                    col_data.push(fields[col_idx].clone());
                } else {
                    col_data.push(String::new());
                }
            }
            row_count += 1;
        }

        // Infer column types and build typed columns
        let mut columns = HashMap::new();
        let column_order: Vec<String> = headers.clone();

        for (col_idx, col_name) in headers.iter().enumerate() {
            let raw_values = &raw_columns[col_idx];
            let column = infer_and_build_column(raw_values);
            columns.insert(col_name.clone(), column);
        }

        Ok(Self {
            columns,
            column_order,
            row_count,
        })
    }

    /// Serializes the table to a CSV string.
    ///
    /// The first line contains column headers, followed by one line per row.
    /// Values are quoted if they contain commas, quotes, or newlines.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::Config`] if the table has inconsistent internal state.
    pub fn to_csv(&self) -> Result<String, PhiMlError> {
        let mut output = String::new();

        // Write header row
        let header_line: Vec<String> = self
            .column_order
            .iter()
            .map(|name| csv_escape_field(name))
            .collect();
        output.push_str(&header_line.join(","));
        output.push('\n');

        // Write data rows
        for row_idx in 0..self.row_count {
            let mut fields = Vec::with_capacity(self.column_order.len());
            for col_name in &self.column_order {
                let column = self.columns.get(col_name).ok_or_else(|| PhiMlError::Config {
                    operation: "MLDataTable::to_csv".to_string(),
                    message: format!("Column '{}' missing from internal storage", col_name),
                })?;
                let value_str = column_value_at(column, row_idx);
                fields.push(csv_escape_field(&value_str));
            }
            output.push_str(&fields.join(","));
            output.push('\n');
        }

        Ok(output)
    }

    /// Appends a row to the table.
    ///
    /// If the table is empty (no columns defined), the first append defines the
    /// schema — column names, order, and types are inferred from the provided
    /// values. Subsequent appends must provide exactly the same set of column
    /// names with type-compatible values.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::TypeMismatch`] if a value's type does not match
    /// the established column type.
    ///
    /// Returns [`PhiMlError::MissingColumn`] if the row is missing a column
    /// that exists in the schema, or contains a column not in the schema.
    pub fn append_row(&mut self, values: HashMap<String, ColumnValue>) -> Result<(), PhiMlError> {
        if self.column_order.is_empty() {
            // First row defines the schema
            self.initialize_schema(values)
        } else {
            self.append_to_existing(values)
        }
    }

    /// Initializes the table schema from the first row of data.
    fn initialize_schema(&mut self, values: HashMap<String, ColumnValue>) -> Result<(), PhiMlError> {
        if values.is_empty() {
            return Ok(());
        }

        // Sort column names for deterministic ordering
        let mut names: Vec<String> = values.keys().cloned().collect();
        names.sort();

        for name in &names {
            let value = &values[name];
            let column = match value {
                ColumnValue::Float64(v) => Column::Float64(vec![*v]),
                ColumnValue::Int64(v) => Column::Int64(vec![*v]),
                ColumnValue::String(v) => Column::String(vec![v.clone()]),
                ColumnValue::Categorical(idx) => Column::Categorical {
                    values: vec![*idx],
                    categories: Vec::new(),
                },
            };
            self.columns.insert(name.clone(), column);
        }

        self.column_order = names;
        self.row_count = 1;
        Ok(())
    }

    /// Splits the table into two at the given ratio with deterministic seed-based shuffling.
    ///
    /// The first table contains approximately `ratio * row_count` rows, and the second
    /// contains the remainder. The split is deterministic for the same seed value.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::Config`] if `ratio` is not in the range `[0.0, 1.0]`.
    pub fn random_split(
        &self,
        ratio: f64,
        seed: u64,
    ) -> Result<(MLDataTable, MLDataTable), PhiMlError> {
        if !(0.0..=1.0).contains(&ratio) {
            return Err(PhiMlError::Config {
                operation: "random_split".to_string(),
                message: format!("ratio must be between 0.0 and 1.0, got {}", ratio),
            });
        }

        // Empty table edge case: return two empty tables
        if self.row_count == 0 {
            return Ok((self.clone(), self.clone()));
        }

        // Generate shuffled indices using a simple xorshift64 PRNG
        let mut indices: Vec<usize> = (0..self.row_count).collect();
        let mut rng_state = seed;
        // Fisher-Yates shuffle with xorshift64
        for i in (1..indices.len()).rev() {
            rng_state = xorshift64(rng_state);
            let j = (rng_state as usize) % (i + 1);
            indices.swap(i, j);
        }

        let split_point = ((self.row_count as f64) * ratio).round() as usize;
        let first_indices = &indices[..split_point];
        let second_indices = &indices[split_point..];

        let first = self.select_rows(first_indices);
        let second = self.select_rows(second_indices);

        Ok((first, second))
    }

    /// Filters rows by a predicate applied to values in the named column.
    ///
    /// Returns a new `MLDataTable` containing only rows where the predicate
    /// returns `true` for the column's value at that row.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::MissingColumn`] if the named column does not exist.
    pub fn filter(
        &self,
        column: &str,
        predicate: impl Fn(&ColumnValue) -> bool,
    ) -> Result<MLDataTable, PhiMlError> {
        let col = self.columns.get(column).ok_or_else(|| PhiMlError::MissingColumn {
            operation: "filter".to_string(),
            column: column.to_string(),
        })?;

        let matching_indices: Vec<usize> = (0..self.row_count)
            .filter(|&i| {
                let value = col.value_at(i);
                predicate(&value)
            })
            .collect();

        Ok(self.select_rows(&matching_indices))
    }

    /// Returns a new table containing only the specified columns.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::MissingColumn`] if any named column does not exist.
    pub fn select_columns(&self, columns: &[&str]) -> Result<MLDataTable, PhiMlError> {
        for &col_name in columns {
            if !self.columns.contains_key(col_name) {
                return Err(PhiMlError::MissingColumn {
                    operation: "select_columns".to_string(),
                    column: col_name.to_string(),
                });
            }
        }

        let new_column_order: Vec<String> = columns.iter().map(|&s| s.to_string()).collect();
        let new_columns: HashMap<String, Column> = columns
            .iter()
            .map(|&name| (name.to_string(), self.columns[name].clone()))
            .collect();

        Ok(MLDataTable {
            columns: new_columns,
            column_order: new_column_order,
            row_count: self.row_count,
        })
    }

    /// Returns a new table without the specified columns.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::MissingColumn`] if any named column does not exist.
    pub fn drop_columns(&self, columns: &[&str]) -> Result<MLDataTable, PhiMlError> {
        for &col_name in columns {
            if !self.columns.contains_key(col_name) {
                return Err(PhiMlError::MissingColumn {
                    operation: "drop_columns".to_string(),
                    column: col_name.to_string(),
                });
            }
        }

        let drop_set: std::collections::HashSet<&str> =
            columns.iter().copied().collect();

        let new_column_order: Vec<String> = self
            .column_order
            .iter()
            .filter(|name| !drop_set.contains(name.as_str()))
            .cloned()
            .collect();

        let new_columns: HashMap<String, Column> = new_column_order
            .iter()
            .map(|name| (name.clone(), self.columns[name].clone()))
            .collect();

        Ok(MLDataTable {
            columns: new_columns,
            column_order: new_column_order,
            row_count: self.row_count,
        })
    }

    /// Creates a new table containing only the rows at the specified indices.
    fn select_rows(&self, indices: &[usize]) -> MLDataTable {
        if self.column_order.is_empty() {
            return MLDataTable {
                columns: HashMap::new(),
                column_order: Vec::new(),
                row_count: 0,
            };
        }

        let new_columns: HashMap<String, Column> = self
            .column_order
            .iter()
            .map(|name| {
                let col = &self.columns[name];
                (name.clone(), col.select_rows(indices))
            })
            .collect();

        MLDataTable {
            columns: new_columns,
            column_order: self.column_order.clone(),
            row_count: indices.len(),
        }
    }

    /// Appends a row to an existing table with schema validation.
    fn append_to_existing(&mut self, values: HashMap<String, ColumnValue>) -> Result<(), PhiMlError> {
        // Check for extra columns not in schema
        for name in values.keys() {
            if !self.columns.contains_key(name) {
                return Err(PhiMlError::MissingColumn {
                    operation: "append_row".to_string(),
                    column: name.clone(),
                });
            }
        }

        // Check for missing columns and type mismatches
        for name in &self.column_order {
            let value = values.get(name).ok_or_else(|| PhiMlError::MissingColumn {
                operation: "append_row".to_string(),
                column: name.clone(),
            })?;

            let column = &self.columns[name];
            let expected_type = column.column_type();

            if !value.is_compatible_with(&expected_type) {
                return Err(PhiMlError::TypeMismatch {
                    column: name.clone(),
                    expected: format!("{:?}", expected_type),
                    actual: format!("{:?}", value.column_type()),
                });
            }
        }

        // All checks passed — append values to columns
        for name in &self.column_order {
            let value = &values[name];
            let column = self.columns.get_mut(name).unwrap();

            match (column, value) {
                (Column::Float64(vec), ColumnValue::Float64(v)) => vec.push(*v),
                (Column::Int64(vec), ColumnValue::Int64(v)) => vec.push(*v),
                (Column::String(vec), ColumnValue::String(v)) => vec.push(v.clone()),
                (Column::Categorical { values: vec, .. }, ColumnValue::Categorical(idx)) => {
                    vec.push(*idx)
                }
                _ => unreachable!("Type check passed but push failed"),
            }
        }

        self.row_count += 1;
        Ok(())
    }
}

impl Default for MLDataTable {
    fn default() -> Self {
        Self::new()
    }
}

// ─── CSV Helper Functions ───────────────────────────────────────────────────

/// Parses a single CSV line into fields, handling quoted fields.
///
/// Supports double-quote escaping (RFC 4180): fields containing commas,
/// newlines, or quotes are enclosed in double quotes, and embedded quotes
/// are escaped by doubling them.
fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                // Check for escaped quote (double quote)
                if chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next(); // consume the second quote
                } else {
                    // End of quoted field
                    in_quotes = false;
                }
            } else {
                current.push(ch);
            }
        } else {
            match ch {
                '"' => {
                    in_quotes = true;
                }
                ',' => {
                    fields.push(current.trim().to_string());
                    current = String::new();
                }
                _ => {
                    current.push(ch);
                }
            }
        }
    }

    // Push the last field
    fields.push(current.trim().to_string());
    fields
}

/// Infers the column type from raw string values and builds a typed `Column`.
///
/// Type inference priority: try f64 first (Float64), then i64 (Int64),
/// otherwise String.
fn infer_and_build_column(raw_values: &[String]) -> Column {
    if raw_values.is_empty() {
        return Column::String(Vec::new());
    }

    // Try parsing all values as i64 first (more specific than f64)
    let all_i64 = raw_values
        .iter()
        .all(|v| v.is_empty() || v.parse::<i64>().is_ok());

    if all_i64 && raw_values.iter().any(|v| !v.is_empty()) {
        // Check if they're also all valid as f64 with decimal points
        // If any value has a decimal point, prefer Float64
        let has_decimal = raw_values.iter().any(|v| v.contains('.'));
        if !has_decimal {
            let values: Vec<i64> = raw_values
                .iter()
                .map(|v| if v.is_empty() { 0 } else { v.parse::<i64>().unwrap() })
                .collect();
            return Column::Int64(values);
        }
    }

    // Try parsing all values as f64
    let all_f64 = raw_values
        .iter()
        .all(|v| v.is_empty() || v.parse::<f64>().is_ok());

    if all_f64 && raw_values.iter().any(|v| !v.is_empty()) {
        let values: Vec<f64> = raw_values
            .iter()
            .map(|v| if v.is_empty() { 0.0 } else { v.parse::<f64>().unwrap() })
            .collect();
        return Column::Float64(values);
    }

    // Default to String
    Column::String(raw_values.to_vec())
}

/// Returns the string representation of a column value at a given row index.
fn column_value_at(column: &Column, row_idx: usize) -> String {
    match column {
        Column::Float64(values) => {
            let v = values[row_idx];
            // Use a format that preserves precision for round-trip
            if v.fract() == 0.0 && v.is_finite() {
                format!("{:.1}", v)
            } else {
                format!("{}", v)
            }
        }
        Column::Int64(values) => format!("{}", values[row_idx]),
        Column::String(values) => values[row_idx].clone(),
        Column::Categorical { values, categories } => {
            let idx = values[row_idx];
            if idx < categories.len() {
                categories[idx].clone()
            } else {
                format!("{}", idx)
            }
        }
    }
}

/// Escapes a field value for CSV output (RFC 4180).
///
/// If the field contains a comma, double quote, or newline, it is enclosed
/// in double quotes with internal quotes doubled.
fn csv_escape_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        let escaped = field.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        field.to_string()
    }
}

/// Simple xorshift64 PRNG for deterministic shuffling.
fn xorshift64(mut state: u64) -> u64 {
    // Ensure state is never zero (xorshift requires non-zero state)
    if state == 0 {
        state = 1;
    }
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_table_is_empty() {
        let table = MLDataTable::new();
        assert_eq!(table.row_count(), 0);
        assert!(table.column_names().is_empty());
    }

    #[test]
    fn test_first_append_defines_schema() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("age".to_string(), ColumnValue::Int64(25));
        row.insert("score".to_string(), ColumnValue::Float64(95.5));
        row.insert("name".to_string(), ColumnValue::String("Bob".to_string()));

        table.append_row(row).unwrap();

        assert_eq!(table.row_count(), 1);
        assert_eq!(table.column_names().len(), 3);
        assert_eq!(table.column_type("age"), Some(ColumnType::Int64));
        assert_eq!(table.column_type("score"), Some(ColumnType::Float64));
        assert_eq!(table.column_type("name"), Some(ColumnType::String));
    }

    #[test]
    fn test_append_multiple_rows() {
        let mut table = MLDataTable::new();

        let mut row1 = HashMap::new();
        row1.insert("x".to_string(), ColumnValue::Float64(1.0));
        row1.insert("y".to_string(), ColumnValue::Int64(10));
        table.append_row(row1).unwrap();

        let mut row2 = HashMap::new();
        row2.insert("x".to_string(), ColumnValue::Float64(2.0));
        row2.insert("y".to_string(), ColumnValue::Int64(20));
        table.append_row(row2).unwrap();

        assert_eq!(table.row_count(), 2);
    }

    #[test]
    fn test_type_mismatch_error() {
        let mut table = MLDataTable::new();

        let mut row1 = HashMap::new();
        row1.insert("value".to_string(), ColumnValue::Float64(1.0));
        table.append_row(row1).unwrap();

        // Try to append a string where float is expected
        let mut row2 = HashMap::new();
        row2.insert("value".to_string(), ColumnValue::String("oops".to_string()));
        let result = table.append_row(row2);

        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::TypeMismatch {
                column,
                expected,
                actual,
            } => {
                assert_eq!(column, "value");
                assert!(expected.contains("Float64"));
                assert!(actual.contains("String"));
            }
            other => panic!("Expected TypeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_missing_column_on_append() {
        let mut table = MLDataTable::new();

        let mut row1 = HashMap::new();
        row1.insert("a".to_string(), ColumnValue::Int64(1));
        row1.insert("b".to_string(), ColumnValue::Int64(2));
        table.append_row(row1).unwrap();

        // Missing column "b"
        let mut row2 = HashMap::new();
        row2.insert("a".to_string(), ColumnValue::Int64(3));
        let result = table.append_row(row2);

        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "b");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_extra_column_on_append() {
        let mut table = MLDataTable::new();

        let mut row1 = HashMap::new();
        row1.insert("a".to_string(), ColumnValue::Int64(1));
        table.append_row(row1).unwrap();

        // Extra column "b" not in schema
        let mut row2 = HashMap::new();
        row2.insert("a".to_string(), ColumnValue::Int64(2));
        row2.insert("b".to_string(), ColumnValue::Int64(3));
        let result = table.append_row(row2);

        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "b");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_column_type_nonexistent() {
        let table = MLDataTable::new();
        assert_eq!(table.column_type("nonexistent"), None);
    }

    #[test]
    fn test_append_empty_row_to_empty_table() {
        let mut table = MLDataTable::new();
        let row = HashMap::new();
        table.append_row(row).unwrap();
        // Empty row on empty table is a no-op
        assert_eq!(table.row_count(), 0);
    }

    #[test]
    fn test_categorical_column() {
        let mut table = MLDataTable::new();

        let mut row = HashMap::new();
        row.insert("category".to_string(), ColumnValue::Categorical(0));
        table.append_row(row).unwrap();

        assert_eq!(
            table.column_type("category"),
            Some(ColumnType::Categorical(Vec::new()))
        );
        assert_eq!(table.row_count(), 1);
    }

    #[test]
    fn test_column_names_are_sorted() {
        let mut table = MLDataTable::new();

        let mut row = HashMap::new();
        row.insert("zebra".to_string(), ColumnValue::Int64(1));
        row.insert("apple".to_string(), ColumnValue::Int64(2));
        row.insert("mango".to_string(), ColumnValue::Int64(3));
        table.append_row(row).unwrap();

        assert_eq!(
            table.column_names(),
            &["apple".to_string(), "mango".to_string(), "zebra".to_string()]
        );
    }

    // ─── Query operation tests ──────────────────────────────────────────────

    fn make_test_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        for i in 0..5 {
            let mut row = HashMap::new();
            row.insert("id".to_string(), ColumnValue::Int64(i));
            row.insert("value".to_string(), ColumnValue::Float64(i as f64 * 10.0));
            row.insert(
                "name".to_string(),
                ColumnValue::String(format!("item_{}", i)),
            );
            table.append_row(row).unwrap();
        }
        table
    }

    #[test]
    fn test_random_split_preserves_total_rows() {
        let table = make_test_table();
        let (a, b) = table.random_split(0.6, 42).unwrap();
        assert_eq!(a.row_count() + b.row_count(), table.row_count());
    }

    #[test]
    fn test_random_split_deterministic() {
        let table = make_test_table();
        let (a1, b1) = table.random_split(0.6, 42).unwrap();
        let (a2, b2) = table.random_split(0.6, 42).unwrap();
        assert_eq!(a1, a2);
        assert_eq!(b1, b2);
    }

    #[test]
    fn test_random_split_different_seeds_differ() {
        let table = make_test_table();
        let (a1, _) = table.random_split(0.6, 42).unwrap();
        let (a2, _) = table.random_split(0.6, 99).unwrap();
        // With different seeds, the splits should (almost certainly) differ
        assert_ne!(a1, a2);
    }

    #[test]
    fn test_random_split_empty_table() {
        let table = MLDataTable::new();
        let (a, b) = table.random_split(0.5, 42).unwrap();
        assert_eq!(a.row_count(), 0);
        assert_eq!(b.row_count(), 0);
    }

    #[test]
    fn test_random_split_ratio_zero() {
        let table = make_test_table();
        let (a, b) = table.random_split(0.0, 42).unwrap();
        assert_eq!(a.row_count(), 0);
        assert_eq!(b.row_count(), 5);
    }

    #[test]
    fn test_random_split_ratio_one() {
        let table = make_test_table();
        let (a, b) = table.random_split(1.0, 42).unwrap();
        assert_eq!(a.row_count(), 5);
        assert_eq!(b.row_count(), 0);
    }

    #[test]
    fn test_random_split_invalid_ratio() {
        let table = make_test_table();
        assert!(table.random_split(1.5, 42).is_err());
        assert!(table.random_split(-0.1, 42).is_err());
    }

    #[test]
    fn test_filter_basic() {
        let table = make_test_table();
        let filtered = table
            .filter("id", |v| matches!(v, ColumnValue::Int64(x) if *x >= 3))
            .unwrap();
        assert_eq!(filtered.row_count(), 2);
    }

    #[test]
    fn test_filter_no_matches() {
        let table = make_test_table();
        let filtered = table
            .filter("id", |v| matches!(v, ColumnValue::Int64(x) if *x > 100))
            .unwrap();
        assert_eq!(filtered.row_count(), 0);
    }

    #[test]
    fn test_filter_all_match() {
        let table = make_test_table();
        let filtered = table.filter("id", |_| true).unwrap();
        assert_eq!(filtered.row_count(), 5);
    }

    #[test]
    fn test_filter_missing_column() {
        let table = make_test_table();
        let result = table.filter("nonexistent", |_| true);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "nonexistent");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_filter_does_not_mutate_original() {
        let table = make_test_table();
        let _filtered = table
            .filter("id", |v| matches!(v, ColumnValue::Int64(x) if *x >= 3))
            .unwrap();
        assert_eq!(table.row_count(), 5);
    }

    #[test]
    fn test_select_columns_basic() {
        let table = make_test_table();
        let selected = table.select_columns(&["id", "name"]).unwrap();
        assert_eq!(selected.column_names().len(), 2);
        assert!(selected.column_names().contains(&"id".to_string()));
        assert!(selected.column_names().contains(&"name".to_string()));
        assert_eq!(selected.row_count(), 5);
    }

    #[test]
    fn test_select_columns_preserves_order() {
        let table = make_test_table();
        let selected = table.select_columns(&["name", "id"]).unwrap();
        assert_eq!(selected.column_names(), &["name".to_string(), "id".to_string()]);
    }

    #[test]
    fn test_select_columns_missing() {
        let table = make_test_table();
        let result = table.select_columns(&["id", "nonexistent"]);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "nonexistent");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_select_columns_does_not_mutate_original() {
        let table = make_test_table();
        let _selected = table.select_columns(&["id"]).unwrap();
        assert_eq!(table.column_names().len(), 3);
    }

    #[test]
    fn test_drop_columns_basic() {
        let table = make_test_table();
        let dropped = table.drop_columns(&["name"]).unwrap();
        assert_eq!(dropped.column_names().len(), 2);
        assert!(!dropped.column_names().contains(&"name".to_string()));
        assert_eq!(dropped.row_count(), 5);
    }

    #[test]
    fn test_drop_columns_missing() {
        let table = make_test_table();
        let result = table.drop_columns(&["nonexistent"]);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "nonexistent");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_drop_columns_does_not_mutate_original() {
        let table = make_test_table();
        let _dropped = table.drop_columns(&["name"]).unwrap();
        assert_eq!(table.column_names().len(), 3);
    }

    #[test]
    fn test_drop_all_columns() {
        let table = make_test_table();
        let dropped = table.drop_columns(&["id", "name", "value"]).unwrap();
        assert_eq!(dropped.column_names().len(), 0);
        assert_eq!(dropped.row_count(), 5);
    }

    #[test]
    fn test_random_split_does_not_mutate_original() {
        let table = make_test_table();
        let _split = table.random_split(0.6, 42).unwrap();
        assert_eq!(table.row_count(), 5);
    }

    // ─── CSV Parsing Tests ──────────────────────────────────────────────────

    #[test]
    fn test_from_csv_basic_numeric() {
        let csv = "age,score\n25,95.5\n30,88.0\n";
        let table = MLDataTable::from_csv_str(csv).unwrap();

        assert_eq!(table.row_count(), 2);
        assert_eq!(table.column_names(), &["age", "score"]);
        assert_eq!(table.column_type("age"), Some(ColumnType::Int64));
        assert_eq!(table.column_type("score"), Some(ColumnType::Float64));

        match table.column("age").unwrap() {
            Column::Int64(vals) => assert_eq!(vals, &[25, 30]),
            other => panic!("Expected Int64, got {:?}", other),
        }
        match table.column("score").unwrap() {
            Column::Float64(vals) => assert_eq!(vals, &[95.5, 88.0]),
            other => panic!("Expected Float64, got {:?}", other),
        }
    }

    #[test]
    fn test_from_csv_mixed_types() {
        let csv = "name,age,salary\nAlice,30,50000.5\nBob,25,60000.0\n";
        let table = MLDataTable::from_csv_str(csv).unwrap();

        assert_eq!(table.row_count(), 2);
        assert_eq!(table.column_type("name"), Some(ColumnType::String));
        assert_eq!(table.column_type("age"), Some(ColumnType::Int64));
        assert_eq!(table.column_type("salary"), Some(ColumnType::Float64));
    }

    #[test]
    fn test_from_csv_all_strings() {
        let csv = "city,country\nNew York,USA\nLondon,UK\n";
        let table = MLDataTable::from_csv_str(csv).unwrap();

        assert_eq!(table.row_count(), 2);
        assert_eq!(table.column_type("city"), Some(ColumnType::String));
        assert_eq!(table.column_type("country"), Some(ColumnType::String));

        match table.column("city").unwrap() {
            Column::String(vals) => assert_eq!(vals, &["New York", "London"]),
            other => panic!("Expected String, got {:?}", other),
        }
    }

    #[test]
    fn test_from_csv_quoted_fields() {
        let csv = "name,description\nAlice,\"Has a, comma\"\nBob,\"Says \"\"hello\"\"\"\n";
        let table = MLDataTable::from_csv_str(csv).unwrap();

        assert_eq!(table.row_count(), 2);
        match table.column("description").unwrap() {
            Column::String(vals) => {
                assert_eq!(vals[0], "Has a, comma");
                assert_eq!(vals[1], "Says \"hello\"");
            }
            other => panic!("Expected String, got {:?}", other),
        }
    }

    #[test]
    fn test_from_csv_empty_file() {
        let csv = "";
        let result = MLDataTable::from_csv_str(csv);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_csv_header_only() {
        let csv = "a,b,c\n";
        let table = MLDataTable::from_csv_str(csv).unwrap();
        assert_eq!(table.row_count(), 0);
        assert_eq!(table.column_names(), &["a", "b", "c"]);
    }

    #[test]
    fn test_from_csv_skips_empty_lines() {
        let csv = "x,y\n1,2\n\n3,4\n";
        let table = MLDataTable::from_csv_str(csv).unwrap();
        assert_eq!(table.row_count(), 2);
    }

    // ─── CSV Serialization Tests ────────────────────────────────────────────

    #[test]
    fn test_to_csv_basic() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("name".to_string(), ColumnValue::String("Alice".to_string()));
        row.insert("age".to_string(), ColumnValue::Int64(30));
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        // Column order is sorted alphabetically
        assert!(csv.contains("age,name"));
        assert!(csv.contains("30,Alice"));
    }

    #[test]
    fn test_to_csv_escapes_commas() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert(
            "desc".to_string(),
            ColumnValue::String("hello, world".to_string()),
        );
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        assert!(csv.contains("\"hello, world\""));
    }

    #[test]
    fn test_to_csv_escapes_quotes() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert(
            "text".to_string(),
            ColumnValue::String("say \"hi\"".to_string()),
        );
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        assert!(csv.contains("\"say \"\"hi\"\"\""));
    }

    #[test]
    fn test_to_csv_empty_table() {
        let table = MLDataTable::new();
        let csv = table.to_csv().unwrap();
        // Empty table with no columns produces just a newline (empty header)
        assert_eq!(csv, "\n");
    }

    #[test]
    fn test_to_csv_float_precision() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("value".to_string(), ColumnValue::Float64(3.14159));
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        assert!(csv.contains("3.14159"));
    }

    // ─── CSV Round-Trip Tests ───────────────────────────────────────────────

    #[test]
    fn test_csv_round_trip_integers() {
        let mut table = MLDataTable::new();
        let mut row1 = HashMap::new();
        row1.insert("x".to_string(), ColumnValue::Int64(1));
        row1.insert("y".to_string(), ColumnValue::Int64(2));
        table.append_row(row1).unwrap();

        let mut row2 = HashMap::new();
        row2.insert("x".to_string(), ColumnValue::Int64(3));
        row2.insert("y".to_string(), ColumnValue::Int64(4));
        table.append_row(row2).unwrap();

        let csv = table.to_csv().unwrap();
        let restored = MLDataTable::from_csv_str(&csv).unwrap();

        assert_eq!(restored.row_count(), table.row_count());
        assert_eq!(restored.column_names(), table.column_names());
        assert_eq!(restored.column_type("x"), table.column_type("x"));
        assert_eq!(restored.column_type("y"), table.column_type("y"));
        assert_eq!(restored.column("x"), table.column("x"));
        assert_eq!(restored.column("y"), table.column("y"));
    }

    #[test]
    fn test_csv_round_trip_floats() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("pi".to_string(), ColumnValue::Float64(3.14));
        row.insert("e".to_string(), ColumnValue::Float64(2.718));
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        let restored = MLDataTable::from_csv_str(&csv).unwrap();

        assert_eq!(restored.row_count(), table.row_count());
        assert_eq!(restored.column_type("pi"), Some(ColumnType::Float64));
        assert_eq!(restored.column_type("e"), Some(ColumnType::Float64));
        assert_eq!(restored.column("pi"), table.column("pi"));
        assert_eq!(restored.column("e"), table.column("e"));
    }

    #[test]
    fn test_csv_round_trip_strings() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert(
            "greeting".to_string(),
            ColumnValue::String("hello".to_string()),
        );
        row.insert(
            "name".to_string(),
            ColumnValue::String("world".to_string()),
        );
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        let restored = MLDataTable::from_csv_str(&csv).unwrap();

        assert_eq!(restored.row_count(), table.row_count());
        assert_eq!(restored.column("greeting"), table.column("greeting"));
        assert_eq!(restored.column("name"), table.column("name"));
    }

    #[test]
    fn test_csv_round_trip_mixed_types() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("name".to_string(), ColumnValue::String("Alice".to_string()));
        row.insert("age".to_string(), ColumnValue::Int64(30));
        row.insert("score".to_string(), ColumnValue::Float64(95.5));
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        let restored = MLDataTable::from_csv_str(&csv).unwrap();

        assert_eq!(restored.row_count(), table.row_count());
        assert_eq!(restored.column_names(), table.column_names());
        assert_eq!(restored.column_type("name"), Some(ColumnType::String));
        assert_eq!(restored.column_type("age"), Some(ColumnType::Int64));
        assert_eq!(restored.column_type("score"), Some(ColumnType::Float64));
    }

    #[test]
    fn test_csv_round_trip_with_special_chars() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert(
            "text".to_string(),
            ColumnValue::String("has, comma".to_string()),
        );
        table.append_row(row).unwrap();

        let csv = table.to_csv().unwrap();
        let restored = MLDataTable::from_csv_str(&csv).unwrap();

        assert_eq!(restored.column("text"), table.column("text"));
    }
}
