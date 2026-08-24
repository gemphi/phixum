//! Shared data types for the tabular ML module.
//!
//! Defines column type discriminants, typed column storage, and individual cell
//! values used throughout `MLDataTable` and tabular task models.

use serde::{Deserialize, Serialize};

/// Column type discriminant for MLDataTable.
///
/// Describes the logical type of a column without carrying data. Used for
/// schema inspection and type-checking on row append operations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColumnType {
    /// 64-bit floating point numeric column.
    Float64,
    /// 64-bit signed integer column.
    Int64,
    /// Variable-length UTF-8 string column.
    String,
    /// Categorical column with a fixed set of known category values.
    Categorical(Vec<std::string::String>),
}

/// A single typed column of data stored as a contiguous vector.
///
/// Each variant holds the full column data for all rows in the table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Column {
    /// Column of 64-bit floating point values.
    Float64(Vec<f64>),
    /// Column of 64-bit signed integer values.
    Int64(Vec<i64>),
    /// Column of UTF-8 string values.
    String(Vec<std::string::String>),
    /// Categorical column storing indices into a category list.
    Categorical {
        /// Per-row category index values.
        values: Vec<usize>,
        /// The ordered list of category names.
        categories: Vec<std::string::String>,
    },
}

impl Column {
    /// Returns the number of rows in this column.
    pub fn len(&self) -> usize {
        match self {
            Column::Float64(v) => v.len(),
            Column::Int64(v) => v.len(),
            Column::String(v) => v.len(),
            Column::Categorical { values, .. } => values.len(),
        }
    }

    /// Returns the value at the given row index as a `ColumnValue`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds.
    pub fn value_at(&self, index: usize) -> ColumnValue {
        match self {
            Column::Float64(v) => ColumnValue::Float64(v[index]),
            Column::Int64(v) => ColumnValue::Int64(v[index]),
            Column::String(v) => ColumnValue::String(v[index].clone()),
            Column::Categorical { values, .. } => ColumnValue::Categorical(values[index]),
        }
    }

    /// Creates a new column containing only the rows at the specified indices.
    ///
    /// # Panics
    ///
    /// Panics if any index is out of bounds.
    pub fn select_rows(&self, indices: &[usize]) -> Column {
        match self {
            Column::Float64(v) => {
                Column::Float64(indices.iter().map(|&i| v[i]).collect())
            }
            Column::Int64(v) => {
                Column::Int64(indices.iter().map(|&i| v[i]).collect())
            }
            Column::String(v) => {
                Column::String(indices.iter().map(|&i| v[i].clone()).collect())
            }
            Column::Categorical { values, categories } => Column::Categorical {
                values: indices.iter().map(|&i| values[i]).collect(),
                categories: categories.clone(),
            },
        }
    }

    /// Returns `true` if the column contains no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the `ColumnType` discriminant for this column.
    pub fn column_type(&self) -> ColumnType {
        match self {
            Column::Float64(_) => ColumnType::Float64,
            Column::Int64(_) => ColumnType::Int64,
            Column::String(_) => ColumnType::String,
            Column::Categorical { categories, .. } => {
                ColumnType::Categorical(categories.clone())
            }
        }
    }
}

/// A single cell value for row-level operations on MLDataTable.
///
/// Used when appending rows or filtering by predicate. Each variant corresponds
/// to a `ColumnType` and holds one scalar value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColumnValue {
    /// A 64-bit floating point cell value.
    Float64(f64),
    /// A 64-bit signed integer cell value.
    Int64(i64),
    /// A UTF-8 string cell value.
    String(std::string::String),
    /// A categorical cell value represented as an index into the category list.
    Categorical(usize),
}

impl ColumnValue {
    /// Returns the `ColumnType` that this value is compatible with.
    ///
    /// Note: For `Categorical`, this returns `Categorical(vec![])` since the
    /// full category list is not available from a single value.
    pub fn column_type(&self) -> ColumnType {
        match self {
            ColumnValue::Float64(_) => ColumnType::Float64,
            ColumnValue::Int64(_) => ColumnType::Int64,
            ColumnValue::String(_) => ColumnType::String,
            ColumnValue::Categorical(_) => ColumnType::Categorical(vec![]),
        }
    }

    /// Returns `true` if this value is compatible with the given column type.
    pub fn is_compatible_with(&self, column_type: &ColumnType) -> bool {
        matches!(
            (self, column_type),
            (ColumnValue::Float64(_), ColumnType::Float64)
                | (ColumnValue::Int64(_), ColumnType::Int64)
                | (ColumnValue::String(_), ColumnType::String)
                | (ColumnValue::Categorical(_), ColumnType::Categorical(_))
        )
    }
}
