//! Logical database type identification and classification.
//!
//! This module provides backend-independent logical database types,
//! canonical type identifiers, and classification methods shared
//! across Qyra.
//!
//! Logical database types describe data categories independently of
//! concrete values, native SQL types, and database-specific storage
//! representations.
//!
//! # Examples
//!
//! ```
//! use qyra_core::datatype::DataType;
//!
//! let data_type = DataType::Int32;
//!
//! assert_eq!(data_type.as_str(), "int32");
//! assert!(data_type.is_integer());
//! assert!(data_type.is_numeric());
//! assert!(!data_type.is_float());
//! ```

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

/// Identifies a logical database type.
///
/// Logical database types describe categories of database data without
/// depending on backend-specific SQL type names, protocol identifiers,
/// or storage representations.
///
/// Each logical type has a canonical lowercase identifier and may
/// belong to one or more classification categories.
///
/// This enumeration is non-exhaustive to accommodate additional
/// logical database types in future releases.
///
/// SQL NULL is represented separately from logical database types.
///
/// # Examples
///
/// ```
/// use qyra_core::DataType;
///
/// let data_type = DataType::Float64;
///
/// assert_eq!(data_type.to_string(), "float64");
/// assert!(data_type.is_numeric());
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataType {
    Boolean,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float32,
    Float64,
    Text,
    Binary,
}

impl DataType {
    /// Returns the canonical identifier of this logical type.
    ///
    /// The returned identifier is a lowercase string with a static
    /// lifetime and is independent of backend-specific SQL type names.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert_eq!(DataType::Boolean.as_str(), "boolean");
    /// assert_eq!(DataType::Int32.as_str(), "int32");
    /// assert_eq!(DataType::UInt64.as_str(), "uint64");
    /// assert_eq!(DataType::Float64.as_str(), "float64");
    /// assert_eq!(DataType::Text.as_str(), "text");
    /// assert_eq!(DataType::Binary.as_str(), "binary");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
            Self::Int8 => "int8",
            Self::Int16 => "int16",
            Self::Int32 => "int32",
            Self::Int64 => "int64",
            Self::UInt8 => "uint8",
            Self::UInt16 => "uint16",
            Self::UInt32 => "uint32",
            Self::UInt64 => "uint64",
            Self::Float32 => "float32",
            Self::Float64 => "float64",
            Self::Text => "text",
            Self::Binary => "binary",
        }
    }

    /// Returns whether this logical type is Boolean.
    ///
    /// Boolean is classified independently of numeric logical types.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Boolean.is_boolean());
    /// assert!(!DataType::Int32.is_boolean());
    /// assert!(!DataType::Text.is_boolean());
    /// ```
    #[must_use]
    pub const fn is_boolean(self) -> bool {
        matches!(self, Self::Boolean)
    }

    /// Returns whether this logical type is an integer.
    ///
    /// Both signed and unsigned integer types belong to this category.
    /// Floating-point and Boolean types are excluded.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Int32.is_integer());
    /// assert!(DataType::UInt64.is_integer());
    /// assert!(!DataType::Float64.is_integer());
    /// assert!(!DataType::Boolean.is_integer());
    /// ```
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.is_signed_integer() || self.is_unsigned_integer()
    }

    /// Returns whether this logical type is a signed integer.
    ///
    /// Signed integer types include the 8-bit, 16-bit, 32-bit, and
    /// 64-bit signed integer representations.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Int8.is_signed_integer());
    /// assert!(DataType::Int64.is_signed_integer());
    /// assert!(!DataType::UInt32.is_signed_integer());
    /// assert!(!DataType::Float32.is_signed_integer());
    /// ```
    #[must_use]
    pub const fn is_signed_integer(self) -> bool {
        matches!(self, Self::Int8 | Self::Int16 | Self::Int32 | Self::Int64)
    }

    /// Returns whether this logical type is an unsigned integer.
    ///
    /// Unsigned integer types include the 8-bit, 16-bit, 32-bit, and
    /// 64-bit unsigned integer representations.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::UInt8.is_unsigned_integer());
    /// assert!(DataType::UInt64.is_unsigned_integer());
    /// assert!(!DataType::Int32.is_unsigned_integer());
    /// assert!(!DataType::Float64.is_unsigned_integer());
    /// ```
    #[must_use]
    pub const fn is_unsigned_integer(self) -> bool {
        matches!(
            self,
            Self::UInt8 | Self::UInt16 | Self::UInt32 | Self::UInt64
        )
    }

    /// Returns whether this logical type is floating-point.
    ///
    /// Both 32-bit and 64-bit floating-point types belong to this
    /// category.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Float32.is_float());
    /// assert!(DataType::Float64.is_float());
    /// assert!(!DataType::Int32.is_float());
    /// assert!(!DataType::UInt64.is_float());
    /// ```
    #[must_use]
    pub const fn is_float(self) -> bool {
        matches!(self, Self::Float32 | Self::Float64)
    }

    /// Returns whether this logical type is numeric.
    ///
    /// Numeric logical types include signed integers, unsigned integers,
    /// and floating-point types.
    ///
    /// Boolean, textual, and binary types are excluded.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Int32.is_numeric());
    /// assert!(DataType::UInt64.is_numeric());
    /// assert!(DataType::Float64.is_numeric());
    ///
    /// assert!(!DataType::Boolean.is_numeric());
    /// assert!(!DataType::Text.is_numeric());
    /// assert!(!DataType::Binary.is_numeric());
    /// ```
    #[must_use]
    pub const fn is_numeric(self) -> bool {
        self.is_integer() || self.is_float()
    }

    /// Returns whether this logical type represents textual data.
    ///
    /// Textual data is represented independently of binary data.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Text.is_text());
    /// assert!(!DataType::Binary.is_text());
    /// assert!(!DataType::Boolean.is_text());
    /// ```
    #[must_use]
    pub const fn is_text(self) -> bool {
        matches!(self, Self::Text)
    }

    /// Returns whether this logical type represents binary data.
    ///
    /// Binary data is represented independently of textual data.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::DataType;
    ///
    /// assert!(DataType::Binary.is_binary());
    /// assert!(!DataType::Text.is_binary());
    /// assert!(!DataType::Int32.is_binary());
    /// ```
    #[must_use]
    pub const fn is_binary(self) -> bool {
        matches!(self, Self::Binary)
    }
}

impl Display for DataType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::datatype::DataType;

    const ALL_DATA_TYPES: [DataType; 13] = [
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
    ];

    #[test]
    fn returns_canonical_data_type_identifiers() {
        let cases = [
            (DataType::Boolean, "boolean"),
            (DataType::Int8, "int8"),
            (DataType::Int16, "int16"),
            (DataType::Int32, "int32"),
            (DataType::Int64, "int64"),
            (DataType::UInt8, "uint8"),
            (DataType::UInt16, "uint16"),
            (DataType::UInt32, "uint32"),
            (DataType::UInt64, "uint64"),
            (DataType::Float32, "float32"),
            (DataType::Float64, "float64"),
            (DataType::Text, "text"),
            (DataType::Binary, "binary"),
        ];

        for (data_type, expected) in cases {
            assert_eq!(data_type.as_str(), expected);
        }
    }

    #[test]
    fn displays_canonical_data_type_identifiers() {
        for data_type in ALL_DATA_TYPES {
            assert_eq!(data_type.to_string(), data_type.as_str(),);
        }
    }

    #[test]
    fn compares_data_type_identities() {
        for (left, data_type) in ALL_DATA_TYPES.into_iter().enumerate() {
            for (right, expected) in ALL_DATA_TYPES.into_iter().enumerate() {
                assert_eq!(
                    data_type == expected,
                    left == right,
                    "unexpected equality between {data_type:?} and {expected:?}",
                );
            }
        }
    }

    #[test]
    fn supports_copy_and_clone() {
        let clone = <DataType as Clone>::clone;

        for data_type in ALL_DATA_TYPES {
            let copied = data_type;
            let cloned = clone(&data_type);

            assert_eq!(copied, data_type);
            assert_eq!(cloned, data_type);
        }
    }

    #[test]
    fn supports_hash_based_collections() {
        let mut data_types = HashSet::from(ALL_DATA_TYPES);

        assert_eq!(data_types.len(), ALL_DATA_TYPES.len());

        for data_type in ALL_DATA_TYPES {
            assert!(data_types.contains(&data_type));
            assert!(!data_types.insert(data_type));
        }

        assert_eq!(data_types.len(), ALL_DATA_TYPES.len());
    }

    #[test]
    fn identifies_boolean_data_type() {
        for data_type in ALL_DATA_TYPES {
            let expected = data_type == DataType::Boolean;

            assert_eq!(
                data_type.is_boolean(),
                expected,
                "unexpected Boolean classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_integer_data_types() {
        let cases = [
            DataType::Int8,
            DataType::Int16,
            DataType::Int32,
            DataType::Int64,
            DataType::UInt8,
            DataType::UInt16,
            DataType::UInt32,
            DataType::UInt64,
        ];

        for data_type in ALL_DATA_TYPES {
            let expected = cases.contains(&data_type);

            assert_eq!(
                data_type.is_integer(),
                expected,
                "unexpected integer classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_signed_integer_data_types() {
        let cases = [
            DataType::Int8,
            DataType::Int16,
            DataType::Int32,
            DataType::Int64,
        ];

        for data_type in ALL_DATA_TYPES {
            let expected = cases.contains(&data_type);

            assert_eq!(
                data_type.is_signed_integer(),
                expected,
                "unexpected signed integer classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_unsigned_integer_data_types() {
        let cases = [
            DataType::UInt8,
            DataType::UInt16,
            DataType::UInt32,
            DataType::UInt64,
        ];

        for data_type in ALL_DATA_TYPES {
            let expected = cases.contains(&data_type);

            assert_eq!(
                data_type.is_unsigned_integer(),
                expected,
                "unexpected unsigned integer classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_float_data_types() {
        let cases = [DataType::Float32, DataType::Float64];

        for data_type in ALL_DATA_TYPES {
            let expected = cases.contains(&data_type);

            assert_eq!(
                data_type.is_float(),
                expected,
                "unexpected floating-point classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_numeric_data_types() {
        let cases = [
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
        ];

        for data_type in ALL_DATA_TYPES {
            let expected = cases.contains(&data_type);

            assert_eq!(
                data_type.is_numeric(),
                expected,
                "unexpected numeric classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_text_data_type() {
        for data_type in ALL_DATA_TYPES {
            let expected = data_type == DataType::Text;

            assert_eq!(
                data_type.is_text(),
                expected,
                "unexpected text classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn identifies_binary_data_type() {
        for data_type in ALL_DATA_TYPES {
            let expected = data_type == DataType::Binary;

            assert_eq!(
                data_type.is_binary(),
                expected,
                "unexpected binary classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn classifies_integers_by_signedness() {
        for data_type in ALL_DATA_TYPES {
            assert_eq!(
                data_type.is_integer(),
                data_type.is_signed_integer() || data_type.is_unsigned_integer(),
                "inconsistent integer classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn classifies_numeric_types_by_integer_or_float() {
        for data_type in ALL_DATA_TYPES {
            assert_eq!(
                data_type.is_numeric(),
                data_type.is_integer() || data_type.is_float(),
                "inconsistent numeric classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn keeps_signed_and_unsigned_integer_types_disjoint() {
        for data_type in ALL_DATA_TYPES {
            assert!(
                !(data_type.is_signed_integer() && data_type.is_unsigned_integer()),
                "overlapping integer signedness for {data_type:?}",
            );
        }
    }

    #[test]
    fn keeps_integer_and_float_types_disjoint() {
        for data_type in ALL_DATA_TYPES {
            assert!(
                !(data_type.is_integer() && data_type.is_float()),
                "overlapping numeric classification for {data_type:?}",
            );
        }
    }

    #[test]
    fn excludes_boolean_from_numeric_types() {
        assert!(!DataType::Boolean.is_numeric());
    }

    #[test]
    fn excludes_text_and_binary_from_numeric_types() {
        assert!(!DataType::Text.is_numeric());
        assert!(!DataType::Binary.is_numeric());
    }
}
