//! SQL dialect identification and parsing.
//!
//! This module provides the supported SQL dialect identities, canonical
//! identifiers, dialect predicates, and string parsing capabilities
//! shared across Qyra.
//!
//! Identifying a dialect does not imply that its corresponding SQL
//! compiler or database driver has been implemented.
//!
//! # Examples
//!
//! ```
//! use qyra_core::dialect::{Dialect, ParseDialectError};
//!
//! let dialect: Dialect = "PostgreSQL".parse()?;
//!
//! assert_eq!(dialect, Dialect::Postgres);
//! assert_eq!(dialect.as_str(), "postgres");
//! # Ok::<(), ParseDialectError>(())
//! ```

use std::error::Error;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// Identifies a supported SQL dialect.
///
/// Each dialect has a canonical lowercase identifier and may support
/// additional aliases when parsed from a string.
///
/// This enumeration is non-exhaustive to accommodate additional dialects
/// in future releases.
///
/// Dialect identification is independent of SQL compilation and database
/// execution capabilities.
///
/// # Examples
///
/// ```
/// use qyra_core::Dialect;
///
/// let dialect = Dialect::Postgres;
///
/// assert_eq!(dialect.to_string(), "postgres");
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dialect {
    Postgres,
    Sqlite,
    MySql,
}

impl Dialect {
    /// Returns the canonical identifier of this dialect.
    ///
    /// The returned identifier is a lowercase string with a static
    /// lifetime and is independent of the alias used during parsing.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Dialect;
    ///
    /// assert_eq!(Dialect::Postgres.as_str(), "postgres");
    /// assert_eq!(Dialect::Sqlite.as_str(), "sqlite");
    /// assert_eq!(Dialect::MySql.as_str(), "mysql");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::Sqlite => "sqlite",
            Self::MySql => "mysql",
        }
    }

    /// Returns whether this dialect is PostgreSQL.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Dialect;
    ///
    /// assert!(Dialect::Postgres.is_postgres());
    /// assert!(!Dialect::Sqlite.is_postgres());
    /// ```
    #[must_use]
    pub const fn is_postgres(self) -> bool {
        matches!(self, Self::Postgres)
    }

    /// Returns whether this dialect is SQLite.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Dialect;
    ///
    /// assert!(Dialect::Sqlite.is_sqlite());
    /// assert!(!Dialect::MySql.is_sqlite());
    /// ```
    #[must_use]
    pub const fn is_sqlite(self) -> bool {
        matches!(self, Self::Sqlite)
    }

    /// Returns whether this dialect is MySQL.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Dialect;
    ///
    /// assert!(Dialect::MySql.is_mysql());
    /// assert!(!Dialect::Postgres.is_mysql());
    /// ```
    #[must_use]
    pub const fn is_mysql(self) -> bool {
        matches!(self, Self::MySql)
    }
}

impl Display for Dialect {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Dialect {
    type Err = ParseDialectError;

    /// Parses a SQL dialect from its canonical identifier or a supported
    /// alias.
    ///
    /// Parsing is ASCII case-insensitive and ignores leading and trailing
    /// whitespace. Internal whitespace is not ignored.
    ///
    /// # Supported identifiers
    ///
    /// | Dialect    | Canonical identifier | Aliases            |
    /// |------------|----------------------|--------------------|
    /// | PostgreSQL | `postgres`           | `postgresql`, `pg` |
    /// | SQLite     | `sqlite`             | `sqlite3`          |
    /// | MySQL      | `mysql`              | None               |
    ///
    /// # Errors
    ///
    /// Returns [`ParseDialectError`] if the input is empty, contains only
    /// whitespace, or does not match a supported identifier.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{Dialect, ParseDialectError};
    ///
    /// assert_eq!("postgres".parse::<Dialect>()?, Dialect::Postgres);
    /// assert_eq!("PostgreSQL".parse::<Dialect>()?, Dialect::Postgres);
    /// assert_eq!(" PG ".parse::<Dialect>()?, Dialect::Postgres);
    /// assert_eq!(" SQLite3 ".parse::<Dialect>()?, Dialect::Sqlite);
    /// assert_eq!("MySQL".parse::<Dialect>()?, Dialect::MySql);
    /// # Ok::<(), ParseDialectError>(())
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        if s.eq_ignore_ascii_case("postgres")
            || s.eq_ignore_ascii_case("postgresql")
            || s.eq_ignore_ascii_case("pg")
        {
            Ok(Self::Postgres)
        } else if s.eq_ignore_ascii_case("sqlite") || s.eq_ignore_ascii_case("sqlite3") {
            Ok(Self::Sqlite)
        } else if s.eq_ignore_ascii_case("mysql") {
            Ok(Self::MySql)
        } else {
            Err(ParseDialectError)
        }
    }
}

/// An error returned when a string does not identify a supported SQL
/// dialect.
///
/// This error does not retain the rejected input, preventing potentially
/// sensitive information from being exposed through diagnostics.
///
/// # Examples
///
/// ```
/// use qyra_core::{Dialect, ParseDialectError};
///
/// let result = "oracle".parse::<Dialect>();
///
/// assert_eq!(result, Err(ParseDialectError));
/// assert_eq!(ParseDialectError.to_string(), "unsupported SQL dialect");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseDialectError;

impl Display for ParseDialectError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("unsupported SQL dialect")
    }
}

impl Error for ParseDialectError {}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::error::Error;

    use crate::dialect::{Dialect, ParseDialectError};

    fn assert_error_traits<T: Error + Send + Sync + 'static>(_: &T) {}

    #[test]
    fn returns_canonical_dialect_identifiers() {
        assert_eq!(Dialect::Postgres.as_str(), "postgres");
        assert_eq!(Dialect::Sqlite.as_str(), "sqlite");
        assert_eq!(Dialect::MySql.as_str(), "mysql");
    }

    #[test]
    fn displays_canonical_dialect_identifiers() {
        assert_eq!(Dialect::Postgres.to_string(), "postgres");
        assert_eq!(Dialect::Sqlite.to_string(), "sqlite");
        assert_eq!(Dialect::MySql.to_string(), "mysql");
    }

    #[test]
    fn compares_dialect_identities() {
        let dialects = [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql];

        for dialect in dialects {
            assert_eq!(dialect, dialect);
        }

        assert_ne!(Dialect::Postgres, Dialect::Sqlite);
        assert_ne!(Dialect::Postgres, Dialect::MySql);
        assert_ne!(Dialect::Sqlite, Dialect::MySql);
    }

    #[test]
    fn supports_copy_and_clone() {
        let dialect = Dialect::Postgres;
        let copied = dialect;

        let clone = <Dialect as Clone>::clone;
        let cloned = clone(&dialect);

        assert_eq!(copied, dialect);
        assert_eq!(cloned, dialect);
    }

    #[test]
    fn supports_hash_based_collections() {
        let mut dialects = HashSet::from([Dialect::Postgres, Dialect::Sqlite, Dialect::MySql]);

        assert_eq!(dialects.len(), 3);

        assert!(dialects.contains(&Dialect::Postgres));
        assert!(dialects.contains(&Dialect::Sqlite));
        assert!(dialects.contains(&Dialect::MySql));

        assert!(!dialects.insert(Dialect::Postgres));
        assert!(!dialects.insert(Dialect::Sqlite));
        assert!(!dialects.insert(Dialect::MySql));

        assert_eq!(dialects.len(), 3);
    }

    #[test]
    fn identifies_postgres_dialect() {
        assert!(Dialect::Postgres.is_postgres());
        assert!(!Dialect::Sqlite.is_postgres());
        assert!(!Dialect::MySql.is_postgres());
    }

    #[test]
    fn identifies_sqlite_dialect() {
        assert!(!Dialect::Postgres.is_sqlite());
        assert!(Dialect::Sqlite.is_sqlite());
        assert!(!Dialect::MySql.is_sqlite());
    }

    #[test]
    fn identifies_mysql_dialect() {
        assert!(!Dialect::Postgres.is_mysql());
        assert!(!Dialect::Sqlite.is_mysql());
        assert!(Dialect::MySql.is_mysql());
    }

    #[test]
    fn parses_canonical_dialect_identifiers() {
        let cases = [
            ("postgres", Dialect::Postgres),
            ("sqlite", Dialect::Sqlite),
            ("mysql", Dialect::MySql),
        ];

        for (input, expected) in cases {
            assert_eq!(input.parse::<Dialect>(), Ok(expected));
        }
    }

    #[test]
    fn parses_supported_dialect_aliases() {
        let cases = [
            ("postgresql", Dialect::Postgres),
            ("pg", Dialect::Postgres),
            ("sqlite3", Dialect::Sqlite),
        ];

        for (input, expected) in cases {
            assert_eq!(input.parse::<Dialect>(), Ok(expected));
        }
    }

    #[test]
    fn parses_dialects_case_insensitively() {
        let cases = [
            ("POSTGRES", Dialect::Postgres),
            ("Postgres", Dialect::Postgres),
            ("POSTGRESQL", Dialect::Postgres),
            ("PostgreSQL", Dialect::Postgres),
            ("PG", Dialect::Postgres),
            ("Pg", Dialect::Postgres),
            ("SQLITE", Dialect::Sqlite),
            ("SQLite", Dialect::Sqlite),
            ("SQLITE3", Dialect::Sqlite),
            ("SQLite3", Dialect::Sqlite),
            ("MYSQL", Dialect::MySql),
            ("MySQL", Dialect::MySql),
        ];

        for (input, expected) in cases {
            assert_eq!(
                input.parse::<Dialect>(),
                Ok(expected),
                "failed to parse {input:?}",
            );
        }
    }

    #[test]
    fn parses_dialects_with_surrounding_whitespace() {
        let cases = [
            (" postgres ", Dialect::Postgres),
            ("\tpostgresql\n", Dialect::Postgres),
            ("\r\npg\t", Dialect::Postgres),
            (" sqlite ", Dialect::Sqlite),
            ("\n SQLite3 \t", Dialect::Sqlite),
            (" mysql ", Dialect::MySql),
            ("\u{00A0}postgres\u{00A0}", Dialect::Postgres),
            ("\u{2003}sqlite\u{2003}", Dialect::Sqlite),
            ("\u{3000}MySQL\u{3000}", Dialect::MySql),
        ];

        for (input, expected) in cases {
            assert_eq!(
                input.parse::<Dialect>(),
                Ok(expected),
                "failed to parse {input:?}",
            );
        }
    }

    #[test]
    fn rejects_unsupported_dialect_identifiers() {
        let cases = ["oracle", "mssql", "mariadb", "db2", "duckdb", "unknown"];

        for input in cases {
            assert_eq!(input.parse::<Dialect>(), Err(ParseDialectError),);
        }
    }

    #[test]
    fn rejects_empty_dialect_identifiers() {
        assert_eq!("".parse::<Dialect>(), Err(ParseDialectError));
    }

    #[test]
    fn rejects_whitespace_only_dialect_identifiers() {
        let cases = [
            " ", "   ", "\t", "\n", "\r\n", " \t\r\n ", "\u{00A0}", "\u{2003}", "\u{3000}",
        ];

        for input in cases {
            assert_eq!(input.parse::<Dialect>(), Err(ParseDialectError),);
        }
    }

    #[test]
    fn rejects_malformed_dialect_identifiers() {
        let cases = [
            "post",
            "post gres",
            "postgre sql",
            "postgresql-extra",
            "xpostgres",
            "sqlite 3",
            "sqlite4",
            "my-sql",
            "my sql",
            "mysql8",
            "postgres\0",
            "\0sqlite",
            "my\0sql",
            "ｍｙｓｑｌ",
        ];

        for input in cases {
            assert_eq!(input.parse::<Dialect>(), Err(ParseDialectError),);
        }
    }

    #[test]
    fn round_trips_canonical_dialect_identifiers() {
        let dialects = [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql];

        for dialect in dialects {
            assert_eq!(dialect.as_str().parse::<Dialect>(), Ok(dialect),);

            assert_eq!(dialect.to_string().parse::<Dialect>(), Ok(dialect),);
        }
    }

    #[test]
    fn normalizes_dialect_aliases_to_canonical_identifiers() {
        let cases = [
            ("postgresql", "postgres"),
            ("pg", "postgres"),
            ("sqlite3", "sqlite"),
            ("PostgreSQL", "postgres"),
            (" PG ", "postgres"),
            (" SQLite3 ", "sqlite"),
        ];

        for (input, expected) in cases {
            assert_eq!(input.parse::<Dialect>().map(Dialect::as_str), Ok(expected),);

            assert_eq!(
                input.parse::<Dialect>().map(|dialect| dialect.to_string()),
                Ok(expected.to_owned()),
            );
        }
    }

    #[test]
    fn displays_approved_parse_error_message() {
        assert_eq!(ParseDialectError.to_string(), "unsupported SQL dialect",);
    }

    #[test]
    fn supports_standard_error_contract() {
        assert_error_traits(&ParseDialectError);
    }

    #[test]
    fn supports_parse_error_value_semantics() {
        let error = ParseDialectError;
        let copied = error;

        let clone = <ParseDialectError as Clone>::clone;
        let cloned = clone(&error);

        assert_eq!(copied, error);
        assert_eq!(cloned, error);
        assert_eq!(error, ParseDialectError);
    }

    #[test]
    fn parse_error_has_no_source() {
        assert!(ParseDialectError.source().is_none());
    }

    #[test]
    fn parse_error_does_not_expose_input() {
        let input = "  SYNTHETIC-SECRET  ";

        let Err(error) = input.parse::<Dialect>() else {
            panic!("unsupported dialect input must be rejected");
        };

        let display = error.to_string();
        let debug = format!("{error:?}");

        assert!(!display.contains(input));
        assert!(!debug.contains(input));

        assert!(!display.to_ascii_lowercase().contains("synthetic-secret"));
        assert!(!debug.to_ascii_lowercase().contains("synthetic-secret"));

        assert_eq!(display, "unsupported SQL dialect");
    }
}
