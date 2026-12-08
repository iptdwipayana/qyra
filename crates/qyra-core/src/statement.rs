//! Owned compiled SQL statement representation.
//!
//! This module provides connection-independent compiled SQL statements containing
//! a target dialect, owned SQL text, and ordered bind parameters. Compiled
//! statements enforce basic SQL representation validity while preserving original
//! SQL text, ownership semantics, and sensitive diagnostic protection.
//!
//! # Examples
//!
//! ```
//! use qyra_core::statement::CompiledStatement;
//! use qyra_core::{Dialect, Parameters};
//!
//! let mut parameters = Parameters::new();
//! parameters.push(42_i32);
//! let statement = CompiledStatement::new(Dialect::Postgres, "SELECT $1", parameters)?;
//! assert_eq!(statement.sql(), "SELECT $1");
//! assert_eq!(statement.parameter_count(), 1);
//! # Ok::<(), qyra_core::CompiledStatementError>(())
//! ```

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};

use crate::dialect::Dialect;
use crate::parameter::Parameters;

/// An owned, connection-independent representation of a compiled SQL statement.
///
/// A statement preserves its explicitly selected dialect, original SQL text,
/// and ordered bind parameters as separate components. Construction rejects
/// empty or whitespace-only SQL and SQL containing NUL characters, but does
/// not validate SQL grammar, placeholder correspondence, or backend support.
///
/// The components are immutable through the public API. Consuming extraction
/// transfers ownership of the original components without cloning them.
/// Equality compares dialect, exact SQL text, and ordered parameter values,
/// including their ordinary Rust floating-point equality semantics.
///
/// Debug formatting exposes only the dialect, a SQL redaction marker, and
/// the parameter count. It does not provide encryption or secure memory
/// erasure; explicit accessors still expose the original contents.
///
/// # Examples
///
/// Construct a statement independently of a connection:
///
/// ```
/// use qyra_core::{CompiledStatement, Dialect, Parameters};
///
/// let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT 1", Parameters::new())?;
/// assert_eq!(statement.dialect(), Dialect::Sqlite);
/// assert!(!statement.has_parameters());
/// # Ok::<(), qyra_core::CompiledStatementError>(())
/// ```
///
/// Preserve ordered parameters separately from SQL text:
///
/// ```
/// use qyra_core::{CompiledStatement, Dialect, Value};
///
/// let statement = CompiledStatement::new(
///     Dialect::MySql,
///     "SELECT ?, ?",
///     vec![Value::Int32(2), Value::Int32(1)],
/// )?;
/// assert_eq!(statement.dialect(), Dialect::MySql);
/// assert_eq!(statement.parameters().as_slice(), &[Value::Int32(2), Value::Int32(1)]);
/// # Ok::<(), qyra_core::CompiledStatementError>(())
/// ```
///
/// Keep SQL and payloads out of diagnostic formatting:
///
/// ```
/// use qyra_core::{CompiledStatement, Dialect, Value};
///
/// let statement = CompiledStatement::new(
///     Dialect::Postgres,
///     "SELECT 'synthetic-secret', $1",
///     vec![Value::from("synthetic-payload")],
/// )?;
/// assert_eq!(
///     format!("{statement:?}"),
///     "CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 1 }",
/// );
/// # Ok::<(), qyra_core::CompiledStatementError>(())
/// ```
#[derive(Clone, PartialEq)]
pub struct CompiledStatement {
    dialect: Dialect,
    sql: String,
    parameters: Parameters,
}

impl CompiledStatement {
    /// Constructs a statement from a dialect, SQL text, and ordered parameters.
    ///
    /// Owned inputs are moved into the statement. Borrowed SQL is converted
    /// into owned text. Whitespace is inspected but not removed from the
    /// stored SQL. Parameter conversion occurs only after SQL validation.
    /// SQL grammar, placeholder correspondence, and backend compatibility are
    /// not checked by this constructor.
    ///
    /// # Errors
    ///
    /// Returns [`CompiledStatementError::EmptySql`] when SQL is empty or
    /// consists exclusively of Unicode whitespace, and
    /// [`CompiledStatementError::ContainsNul`] when SQL contains a NUL character.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Value};
    ///
    /// let statement = CompiledStatement::new(
    ///     Dialect::Postgres,
    ///     String::from("SELECT $1"),
    ///     vec![Value::Int32(42)],
    /// )?;
    /// assert_eq!(statement.parameter_count(), 1);
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    ///
    /// Invalid SQL representations return typed errors:
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, CompiledStatementError, Dialect, Parameters};
    ///
    /// assert_eq!(
    ///     CompiledStatement::new(Dialect::Sqlite, " \t\n", Parameters::new()),
    ///     Err(CompiledStatementError::EmptySql),
    /// );
    /// assert_eq!(
    ///     CompiledStatement::new(Dialect::Sqlite, "SELECT\0 1", Parameters::new()),
    ///     Err(CompiledStatementError::ContainsNul),
    /// );
    /// ```
    pub fn new(
        dialect: Dialect,
        sql: impl Into<String>,
        parameters: impl Into<Parameters>,
    ) -> Result<Self, CompiledStatementError> {
        let sql = sql.into();

        if sql.trim().is_empty() {
            return Err(CompiledStatementError::EmptySql);
        }

        if sql.contains('\0') {
            return Err(CompiledStatementError::ContainsNul);
        }

        Ok(Self {
            dialect,
            sql,
            parameters: parameters.into(),
        })
    }

    /// Returns the explicitly selected target dialect.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Parameters};
    ///
    /// let statement = CompiledStatement::new(Dialect::MySql, "SELECT 1", Parameters::new())?;
    /// assert_eq!(statement.dialect(), Dialect::MySql);
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    #[must_use]
    pub const fn dialect(&self) -> Dialect {
        self.dialect
    }

    /// Borrows the original SQL text without normalization or allocation.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Parameters};
    ///
    /// let statement = CompiledStatement::new(Dialect::Postgres, "  SELECT 1;  ", Parameters::new())?;
    /// assert_eq!(statement.sql(), "  SELECT 1;  ");
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    #[must_use]
    pub fn sql(&self) -> &str {
        self.sql.as_str()
    }

    /// Borrows the ordered bind parameter collection without cloning values.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Value};
    ///
    /// let statement = CompiledStatement::new(
    ///     Dialect::Postgres,
    ///     "SELECT $1, $2",
    ///     vec![Value::Int32(7), Value::null()],
    /// )?;
    /// assert_eq!(statement.parameters().get(0), Some(&Value::Int32(7)));
    /// assert_eq!(statement.parameters().get(1), Some(&Value::null()));
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    #[must_use]
    pub const fn parameters(&self) -> &Parameters {
        &self.parameters
    }

    /// Returns the number of stored bind parameters, not SQL placeholders.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Value};
    ///
    /// let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT ?", vec![Value::null()])?;
    /// assert_eq!(statement.parameter_count(), 1);
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    #[must_use]
    pub fn parameter_count(&self) -> usize {
        self.parameters.len()
    }

    /// Returns whether at least one bind parameter is stored.
    ///
    /// A SQL NULL counts as a stored parameter.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Parameters, Value};
    ///
    /// let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT 1", Parameters::new())?;
    /// assert!(!statement.has_parameters());
    /// let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT ?", vec![Value::null()])?;
    /// assert!(statement.has_parameters());
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    #[must_use]
    pub fn has_parameters(&self) -> bool {
        !self.parameters.is_empty()
    }

    /// Consumes the statement and returns its original owned components.
    ///
    /// The tuple order is dialect, SQL text, and ordered parameters. The
    /// original allocations are transferred without cloning or reallocating.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{CompiledStatement, Dialect, Value};
    ///
    /// let statement = CompiledStatement::new(
    ///     Dialect::Postgres,
    ///     "SELECT $1",
    ///     vec![Value::Int32(42)],
    /// )?;
    /// let (dialect, sql, parameters) = statement.into_parts();
    /// let statement = CompiledStatement::new(dialect, sql, parameters)?;
    /// assert_eq!(statement.sql(), "SELECT $1");
    /// assert_eq!(statement.parameters().get(0), Some(&Value::Int32(42)));
    /// # Ok::<(), qyra_core::CompiledStatementError>(())
    /// ```
    #[must_use]
    pub fn into_parts(self) -> (Dialect, String, Parameters) {
        (self.dialect, self.sql, self.parameters)
    }
}

impl Debug for CompiledStatement {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CompiledStatement {{ dialect: {:?}, sql: <redacted>, parameter_count: {} }}",
            self.dialect,
            self.parameter_count(),
        )
    }
}

/// Describes a basic SQL representation validation failure.
///
/// Errors retain neither SQL text nor parameter values and have no underlying
/// source. The enumeration is non-exhaustive to allow future extension.
///
/// # Examples
///
/// ```
/// use qyra_core::statement::{CompiledStatement, CompiledStatementError};
/// use qyra_core::{Dialect, Parameters};
///
/// assert_eq!(
///     CompiledStatement::new(Dialect::Postgres, "", Parameters::new()),
///     Err(CompiledStatementError::EmptySql),
/// );
/// assert_eq!(CompiledStatementError::EmptySql.to_string(), "SQL text must not be empty");
/// assert_eq!(
///     CompiledStatementError::ContainsNul.to_string(),
///     "SQL text must not contain NUL characters",
/// );
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompiledStatementError {
    EmptySql,
    ContainsNul,
}

impl Display for CompiledStatementError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySql => f.write_str("SQL text must not be empty"),
            Self::ContainsNul => f.write_str("SQL text must not contain NUL characters"),
        }
    }
}

impl Error for CompiledStatementError {}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::datatype::DataType;
    use crate::dialect::Dialect;
    use crate::parameter::Parameters;
    use crate::statement::{CompiledStatement, CompiledStatementError};
    use crate::value::Value;

    fn assert_error_traits<T: Error + Send + Sync + 'static>(_: &T) {}

    #[test]
    fn constructs_statements_for_all_supported_dialects() -> Result<(), CompiledStatementError> {
        for dialect in [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql] {
            let statement = CompiledStatement::new(dialect, "SELECT 1", Parameters::new())?;
            assert_eq!(statement.dialect(), dialect);
            assert_eq!(statement.sql(), "SELECT 1");
            assert!(statement.parameters().is_empty());
        }
        Ok(())
    }

    #[test]
    fn constructs_statements_from_owned_inputs() -> Result<(), CompiledStatementError> {
        let sql = String::from("SELECT $1");
        let parameters = Parameters::from(vec![Value::Int32(42)]);
        let statement = CompiledStatement::new(Dialect::Postgres, sql, parameters)?;
        assert_eq!(statement.sql(), "SELECT $1");
        assert_eq!(statement.parameters().as_slice(), &[Value::Int32(42)]);
        Ok(())
    }

    #[test]
    fn constructs_statements_from_convertible_inputs() -> Result<(), CompiledStatementError> {
        let statement =
            CompiledStatement::new(Dialect::MySql, "SELECT ?", vec![Value::from("Qyra")])?;
        assert_eq!(statement.sql(), "SELECT ?");
        assert_eq!(statement.parameters().as_slice(), &[Value::from("Qyra")]);
        let statement = CompiledStatement::new(
            Dialect::MySql,
            String::from("SELECT ?"),
            vec![Value::Int32(42)],
        )?;
        assert_eq!(statement.parameters().as_slice(), &[Value::Int32(42)]);
        Ok(())
    }

    #[test]
    fn constructs_statements_without_parameters() -> Result<(), CompiledStatementError> {
        let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT 1", Parameters::new())?;
        assert!(statement.parameters().is_empty());
        let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT 1", Vec::<Value>::new())?;
        assert_eq!(statement.parameter_count(), 0);
        assert!(!statement.has_parameters());
        Ok(())
    }

    #[test]
    fn rejects_empty_sql() {
        assert_eq!(
            CompiledStatement::new(Dialect::Postgres, "", Parameters::new()),
            Err(CompiledStatementError::EmptySql),
        );
        assert_eq!(
            CompiledStatement::new(Dialect::Postgres, String::new(), Parameters::new()),
            Err(CompiledStatementError::EmptySql),
        );
    }

    #[test]
    fn rejects_whitespace_only_sql() {
        for sql in [" ", "   ", "\t", "\n", "\r", " \t\n\r\x0c"] {
            assert_eq!(
                CompiledStatement::new(Dialect::Postgres, sql, Parameters::new()),
                Err(CompiledStatementError::EmptySql),
            );
        }
    }

    #[test]
    fn rejects_unicode_whitespace_only_sql() {
        for sql in ["\u{00a0}", "\u{2003}", "\u{3000}", " \u{2003}\t"] {
            assert_eq!(
                CompiledStatement::new(Dialect::Postgres, sql, Parameters::new()),
                Err(CompiledStatementError::EmptySql),
            );
        }
    }

    #[test]
    fn rejects_sql_containing_nul() {
        for sql in [
            "\0",
            " \0 ",
            "\0SELECT 1",
            "SELECT\0 1",
            "SELECT 1\0",
            "SELECT 'synthetic-secret\0'",
            "-- synthetic-secret\0",
        ] {
            assert_eq!(
                CompiledStatement::new(Dialect::Postgres, sql, Parameters::new()),
                Err(CompiledStatementError::ContainsNul),
            );
        }
    }

    #[test]
    fn preserves_original_sql_text() -> Result<(), CompiledStatementError> {
        for sql in [
            "SELECT 1",
            "  SELECT 1  ",
            "SELECT 1;",
            "\nSELECT\n    id\nFROM users\n",
            "SELECT '你好'",
            "\u{2003}SELECT 1\u{3000}",
            r"SELECT '\0'",
        ] {
            let statement = CompiledStatement::new(Dialect::Postgres, sql, Parameters::new())?;
            assert_eq!(statement.sql().as_bytes(), sql.as_bytes());
        }
        Ok(())
    }

    #[test]
    fn does_not_validate_sql_grammar_or_placeholder_correspondence()
    -> Result<(), CompiledStatementError> {
        for sql in ["INVALID SQL", "-- comment only", "SELECT $1", "SELECT ?"] {
            let statement = CompiledStatement::new(Dialect::Postgres, sql, Parameters::new())?;
            assert_eq!(statement.sql(), sql);
            assert!(!statement.has_parameters());
        }
        let statement = CompiledStatement::new(
            Dialect::Postgres,
            "SELECT 1",
            vec![Value::Int32(42), Value::null()],
        )?;
        assert_eq!(statement.parameter_count(), 2);
        Ok(())
    }

    #[test]
    fn returns_statement_dialect() -> Result<(), CompiledStatementError> {
        for dialect in [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql] {
            let statement = CompiledStatement::new(dialect, "SELECT 1", Parameters::new())?;
            assert_eq!(statement.dialect(), dialect);
        }
        Ok(())
    }

    #[test]
    fn borrows_statement_sql() -> Result<(), CompiledStatementError> {
        let sql = String::from("  SELECT 1;  ");
        let pointer = sql.as_ptr();
        let statement = CompiledStatement::new(Dialect::Sqlite, sql, Parameters::new())?;
        assert_eq!(statement.sql(), "  SELECT 1;  ");
        assert_eq!(statement.sql().as_ptr(), pointer);
        assert!(std::ptr::eq(statement.sql(), statement.sql.as_str()));
        Ok(())
    }

    #[test]
    fn borrows_statement_parameters() -> Result<(), CompiledStatementError> {
        let mut values = vec![Value::Int32(7), Value::Int32(7), Value::null()];
        for value in [
            DataType::Boolean,
            DataType::Int8,
            DataType::Int16,
            DataType::Int32,
            DataType::Int64,
            DataType::UInt8,
            DataType::UInt16,
            DataType::UInt32,
            DataType::UInt64,
            DataType::Float32,
            DataType::Float64,
            DataType::Text,
            DataType::Binary,
        ] {
            values.push(Value::typed_null(value));
        }
        let expected = values.clone();
        let pointer = values.as_ptr();
        let statement = CompiledStatement::new(Dialect::Postgres, "SELECT 1", values)?;
        assert_eq!(statement.parameters().as_slice(), expected.as_slice());
        assert_eq!(statement.parameters().as_slice().as_ptr(), pointer);
        assert!(std::ptr::eq(
            statement.parameters(),
            &raw const statement.parameters
        ));
        Ok(())
    }

    #[test]
    fn returns_statement_parameter_count() -> Result<(), CompiledStatementError> {
        for values in [
            vec![],
            vec![Value::null()],
            vec![Value::Int32(1), Value::Int32(1)],
        ] {
            let expected = values.len();
            let statement = CompiledStatement::new(Dialect::Postgres, "SELECT 1", values)?;
            assert_eq!(statement.parameter_count(), expected);
        }
        Ok(())
    }

    #[test]
    fn identifies_statements_with_parameters() -> Result<(), CompiledStatementError> {
        let statement = CompiledStatement::new(Dialect::Postgres, "SELECT 1", Parameters::new())?;
        assert!(!statement.has_parameters());
        for value in [
            Value::Int32(0),
            Value::null(),
            Value::typed_null(DataType::Text),
        ] {
            let statement = CompiledStatement::new(Dialect::Postgres, "SELECT $1", vec![value])?;
            assert!(statement.has_parameters());
        }
        Ok(())
    }

    #[test]
    fn consumes_statement_into_ordered_parts() -> Result<(), CompiledStatementError> {
        let statement = CompiledStatement::new(
            Dialect::MySql,
            "SELECT ?, ?",
            vec![Value::Int32(1), Value::null()],
        )?;
        let (dialect, sql, parameters) = statement.into_parts();
        assert_eq!(dialect, Dialect::MySql);
        assert_eq!(sql, "SELECT ?, ?");
        assert_eq!(parameters.as_slice(), &[Value::Int32(1), Value::null()]);
        Ok(())
    }

    #[test]
    fn preserves_owned_statement_allocations() -> Result<(), CompiledStatementError> {
        let mut sql = String::with_capacity(128);
        sql.push_str("SELECT $1");
        let sql_pointer = sql.as_ptr();
        let sql_capacity = sql.capacity();
        let mut values = Vec::with_capacity(16);
        values.push(Value::from("owned"));
        let parameters_pointer = values.as_ptr();
        let parameters_capacity = values.capacity();
        let pointer = values.first().and_then(Value::as_str).map(str::as_ptr);
        let statement = CompiledStatement::new(Dialect::Postgres, sql, values)?;
        assert_eq!(statement.sql().as_ptr(), sql_pointer);
        assert_eq!(
            statement.parameters().as_slice().as_ptr(),
            parameters_pointer
        );
        let (dialect, sql, parameters) = statement.into_parts();
        assert_eq!(dialect, Dialect::Postgres);
        assert_eq!(sql.as_ptr(), sql_pointer);
        assert_eq!(sql.capacity(), sql_capacity);
        let values = parameters.into_vec();
        assert_eq!(values.as_ptr(), parameters_pointer);
        assert_eq!(values.capacity(), parameters_capacity);
        assert_eq!(
            values.first().and_then(Value::as_str).map(str::as_ptr),
            pointer
        );
        Ok(())
    }

    #[test]
    fn reconstructs_statement_from_owned_parts() -> Result<(), CompiledStatementError> {
        let original = CompiledStatement::new(
            Dialect::Sqlite,
            "  SELECT ?, ?;  ",
            vec![
                Value::typed_null(DataType::Text),
                Value::from(vec![1_u8, 2]),
            ],
        )?;
        let statement = original.clone();
        let sql_pointer = statement.sql().as_ptr();
        let parameters_pointer = statement.parameters().as_slice().as_ptr();
        let (dialect, sql, parameters) = statement.into_parts();
        let reconstructed = CompiledStatement::new(dialect, sql, parameters)?;
        assert_eq!(reconstructed, original);
        assert_eq!(reconstructed.sql().as_ptr(), sql_pointer);
        assert_eq!(
            reconstructed.parameters().as_slice().as_ptr(),
            parameters_pointer
        );
        Ok(())
    }

    #[test]
    fn clones_statements_independently() -> Result<(), CompiledStatementError> {
        let statement = CompiledStatement::new(
            Dialect::Postgres,
            "SELECT $1, $2",
            vec![Value::from("owned text"), Value::from(vec![1_u8, 2])],
        )?;
        let cloned = statement.clone();
        assert_eq!(statement, cloned);
        assert_ne!(statement.sql().as_ptr(), cloned.sql().as_ptr());
        assert_ne!(
            statement.parameters().as_slice().as_ptr(),
            cloned.parameters().as_slice().as_ptr(),
        );
        assert_ne!(
            statement
                .parameters()
                .get(0)
                .and_then(Value::as_str)
                .map(str::as_ptr),
            cloned
                .parameters()
                .get(0)
                .and_then(Value::as_str)
                .map(str::as_ptr),
        );
        assert_ne!(
            statement
                .parameters()
                .get(1)
                .and_then(Value::as_bytes)
                .map(<[u8]>::as_ptr),
            cloned
                .parameters()
                .get(1)
                .and_then(Value::as_bytes)
                .map(<[u8]>::as_ptr),
        );
        let (dialect, mut sql, mut parameters) = cloned.into_parts();
        sql.push_str("; ");
        parameters.clear();
        let cloned = CompiledStatement::new(dialect, sql, parameters)?;
        assert_ne!(statement, cloned);
        assert_eq!(statement.sql(), "SELECT $1, $2");
        assert_eq!(statement.parameter_count(), 2);
        Ok(())
    }

    #[test]
    fn compares_statements_structurally() -> Result<(), CompiledStatementError> {
        let left = CompiledStatement::new(Dialect::Sqlite, "SELECT 1", vec![Value::null()])?;
        let mut sql = String::with_capacity(128);
        sql.push_str("SELECT 1");
        let mut parameters = Parameters::with_capacity(16);
        parameters.push(Value::null());
        let right = CompiledStatement::new(Dialect::Sqlite, sql, parameters)?;
        assert_eq!(left, right);
        Ok(())
    }

    #[test]
    fn distinguishes_statements_by_dialect() -> Result<(), CompiledStatementError> {
        let dialects = [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql];
        for left in dialects {
            for right in dialects {
                let statement = CompiledStatement::new(left, "SELECT 1", Parameters::new())?;
                let expected = CompiledStatement::new(right, "SELECT 1", Parameters::new())?;
                assert_eq!(statement == expected, left == right);
            }
        }
        Ok(())
    }

    #[test]
    fn distinguishes_statements_by_sql_text() -> Result<(), CompiledStatementError> {
        let left = CompiledStatement::new(Dialect::Postgres, "SELECT 1", Parameters::new())?;
        for sql in [
            "select 1",
            "SELECT 2",
            " SELECT 1",
            "SELECT 1;",
            "SELECT 1\n",
        ] {
            let right = CompiledStatement::new(Dialect::Postgres, sql, Parameters::new())?;
            assert_ne!(left, right);
        }
        Ok(())
    }

    #[test]
    fn distinguishes_statements_by_parameters() -> Result<(), CompiledStatementError> {
        let values = vec![
            Value::Int32(1),
            Value::Int32(2),
            Value::typed_null(DataType::Int32),
        ];
        let left = CompiledStatement::new(Dialect::Postgres, "SELECT 1", values.clone())?;
        let right = CompiledStatement::new(Dialect::Postgres, "SELECT 1", values)?;
        assert_eq!(left, right);
        for values in [
            vec![
                Value::Int32(2),
                Value::Int32(1),
                Value::typed_null(DataType::Int32),
            ],
            vec![
                Value::Int64(1),
                Value::Int32(2),
                Value::typed_null(DataType::Int32),
            ],
            vec![
                Value::Int32(1),
                Value::Int32(1),
                Value::typed_null(DataType::Int32),
            ],
            vec![Value::Int32(1), Value::Int32(2)],
            vec![
                Value::Int32(1),
                Value::Int32(2),
                Value::typed_null(DataType::Text),
            ],
            vec![Value::Int32(1), Value::Int32(2), Value::null()],
        ] {
            let right = CompiledStatement::new(Dialect::Postgres, "SELECT 1", values)?;
            assert_ne!(left, right);
        }
        Ok(())
    }

    #[test]
    fn preserves_statement_floating_point_equality_semantics() -> Result<(), CompiledStatementError>
    {
        for value in [Value::Float32(f32::NAN), Value::Float64(f64::NAN)] {
            let statement = CompiledStatement::new(Dialect::Postgres, "SELECT $1", vec![value])?;
            assert!(!PartialEq::eq(&statement, &statement));
            assert_ne!(statement, statement.clone());
        }
        for (left, right, expected) in [
            (Value::Float32(0.0), Value::Float32(-0.0), true),
            (Value::Float64(0.0), Value::Float64(-0.0), true),
            (
                Value::Float32(f32::INFINITY),
                Value::Float32(f32::INFINITY),
                true,
            ),
            (
                Value::Float64(f64::INFINITY),
                Value::Float64(f64::INFINITY),
                true,
            ),
            (
                Value::Float32(f32::INFINITY),
                Value::Float32(f32::NEG_INFINITY),
                false,
            ),
            (
                Value::Float64(f64::INFINITY),
                Value::Float64(f64::NEG_INFINITY),
                false,
            ),
        ] {
            let left = CompiledStatement::new(Dialect::Postgres, "SELECT $1", vec![left])?;
            let right = CompiledStatement::new(Dialect::Postgres, "SELECT $1", vec![right])?;
            assert_eq!(left == right, expected);
        }
        Ok(())
    }

    #[test]
    fn displays_compiled_statement_error_messages() {
        assert_eq!(
            CompiledStatementError::EmptySql.to_string(),
            "SQL text must not be empty"
        );
        assert_eq!(
            CompiledStatementError::ContainsNul.to_string(),
            "SQL text must not contain NUL characters",
        );
        let result = CompiledStatement::new(
            Dialect::Postgres,
            "SELECT 'synthetic-secret\0'",
            vec![Value::from("synthetic-payload")],
        );
        assert_eq!(result, Err(CompiledStatementError::ContainsNul));
        assert_eq!(format!("{result:?}"), "Err(ContainsNul)");
        assert_eq!(format!("{result:#?}"), "Err(\n    ContainsNul,\n)");
    }

    #[test]
    fn supports_standard_error_contract() {
        assert_error_traits(&CompiledStatementError::EmptySql);
        assert_error_traits(&CompiledStatementError::ContainsNul);
        let error: &dyn Error = &CompiledStatementError::EmptySql;
        assert_eq!(error.to_string(), "SQL text must not be empty");
    }

    #[test]
    fn supports_compiled_statement_error_value_semantics() {
        let clone = <CompiledStatementError as Clone>::clone;
        for error in [
            CompiledStatementError::EmptySql,
            CompiledStatementError::ContainsNul,
        ] {
            let original = error;
            let cloned = clone(&error);
            assert_eq!(original, error);
            assert_eq!(cloned, error);
        }
        assert_ne!(
            CompiledStatementError::EmptySql,
            CompiledStatementError::ContainsNul
        );
        assert_eq!(
            format!("{:?}", CompiledStatementError::EmptySql),
            "EmptySql"
        );
        assert_eq!(
            format!("{:?}", CompiledStatementError::ContainsNul),
            "ContainsNul"
        );
    }

    #[test]
    fn compiled_statement_errors_have_no_source() {
        for error in [
            CompiledStatementError::EmptySql,
            CompiledStatementError::ContainsNul,
        ] {
            assert!(error.source().is_none());
        }
    }

    #[test]
    fn redacts_statement_sql_and_parameter_payloads() -> Result<(), CompiledStatementError> {
        let values = vec![
            Value::Boolean(true),
            Value::Int8(-12),
            Value::Int16(-123),
            Value::Int32(-1234),
            Value::Int64(-12345),
            Value::UInt8(12),
            Value::UInt16(123),
            Value::UInt32(1234),
            Value::UInt64(12345),
            Value::Float32(1.25),
            Value::Float64(2.5),
            Value::from("synthetic-secret"),
            Value::from(vec![11_u8, 22, 33]),
            Value::typed_null(DataType::Text),
            Value::null(),
        ];
        let cases = [
            (
                Dialect::Postgres,
                "CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 15 }",
            ),
            (
                Dialect::Sqlite,
                "CompiledStatement { dialect: Sqlite, sql: <redacted>, parameter_count: 15 }",
            ),
            (
                Dialect::MySql,
                "CompiledStatement { dialect: MySql, sql: <redacted>, parameter_count: 15 }",
            ),
        ];
        for (dialect, expected) in cases {
            let statement =
                CompiledStatement::new(dialect, "SELECT 'synthetic-sql'", values.clone())?;
            assert_eq!(format!("{statement:?}"), expected);
            assert_eq!(format!("{statement:#?}"), expected);
        }
        Ok(())
    }

    #[test]
    fn displays_statement_debug_without_parameters() -> Result<(), CompiledStatementError> {
        let statement =
            CompiledStatement::new(Dialect::Sqlite, "SELECT 1", Parameters::with_capacity(16))?;
        assert_eq!(
            format!("{statement:?}"),
            "CompiledStatement { dialect: Sqlite, sql: <redacted>, parameter_count: 0 }",
        );
        Ok(())
    }

    #[test]
    fn redacts_statement_under_alternate_debug() -> Result<(), CompiledStatementError> {
        let statement = CompiledStatement::new(
            Dialect::MySql,
            "SELECT 'synthetic-sql', ?",
            vec![Value::from("synthetic-payload")],
        )?;
        let expected = "CompiledStatement { dialect: MySql, sql: <redacted>, parameter_count: 1 }";
        assert_eq!(format!("{statement:#?}"), expected);
        assert_eq!(format!("{statement:?}"), expected);
        Ok(())
    }

    #[test]
    fn redacts_statements_inside_debug_collections() -> Result<(), CompiledStatementError> {
        let statements = [CompiledStatement::new(
            Dialect::Postgres,
            "SELECT 'synthetic-sql', $1",
            vec![Value::from("synthetic-payload")],
        )?];
        assert_eq!(
            format!("{statements:?}"),
            "[CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 1 }]",
        );
        assert_eq!(
            format!("{statements:#?}"),
            "[\n    CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 1 },\n]",
        );
        Ok(())
    }
}
