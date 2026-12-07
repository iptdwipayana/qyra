//! Owned database values and strict value conversions.
//!
//! This module provides backend-independent database values, typed and
//! untyped SQL NULL representations, non-consuming value inspection,
//! and consuming value extraction.
//!
//! Database values preserve their logical type information and protect
//! concrete payloads from unintended diagnostic disclosure.
//!
//! # Examples
//!
//! ```
//! use qyra_core::datatype::DataType;
//! use qyra_core::value::Value;
//!
//! let value = Value::from(42_i32);
//! assert_eq!(value.data_type(), Some(DataType::Int32));
//! assert_eq!(value.as_i32(), Some(42));
//! assert_eq!(value.as_i64(), None);
//! ```

use std::error::Error;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;

use crate::datatype::DataType;

macro_rules! impl_value_from {
    ($ty:ty, $variant:ident) => {
        #[doc = "Converts an owned Rust value into its corresponding database value."]
        impl From<$ty> for Value {
            fn from(value: $ty) -> Self {
                Self::$variant(value)
            }
        }
    };
}

macro_rules! impl_value_from_option {
    ($ty:ty, $variant:ident) => {
        #[doc = "Converts an optional value, preserving the logical type when absent."]
        impl From<Option<$ty>> for Value {
            fn from(value: Option<$ty>) -> Self {
                value.map_or(Self::typed_null(DataType::$variant), Self::$variant)
            }
        }
    };
}

macro_rules! impl_value_try_from {
    ($ty:ty, $variant:ident) => {
        #[doc = "Consumes an exactly matching database value without coercion."]
        impl TryFrom<Value> for $ty {
            type Error = ValueConversionError;

            /// Extracts the payload from an exactly matching concrete value.
            ///
            /// # Errors
            ///
            /// Returns [`ValueConversionError::UnexpectedNull`] for SQL NULL
            /// or [`ValueConversionError::TypeMismatch`] for a different type.
            fn try_from(value: Value) -> Result<Self, Self::Error> {
                match value {
                    Value::$variant(value) => Ok(value),
                    value => {
                        let expected = DataType::$variant;

                        match (value.is_null(), value.data_type()) {
                            (false, Some(actual)) => {
                                Err(ValueConversionError::TypeMismatch { expected, actual })
                            }
                            (_, null_type) => Err(ValueConversionError::UnexpectedNull {
                                expected,
                                null_type,
                            }),
                        }
                    }
                }
            }
        }
    };
}

/// Represents an owned, backend-independent database value.
///
/// Concrete values have an exact logical type. SQL NULL may carry an
/// intended logical type or remain untyped. Text and binary data are owned;
/// borrowed extraction does not allocate, and successful consuming extraction
/// transfers ownership of the payload.
///
/// Equality compares variants and payloads using ordinary Rust equality,
/// including floating-point semantics: `NaN` is unequal to itself, and
/// positive and negative zero compare equal.
///
/// `Debug` formatting redacts every concrete payload. Only variant names and
/// SQL NULL type metadata are exposed. Explicit extraction still exposes data.
/// This enumeration is non-exhaustive to accommodate future logical types.
///
/// # Examples
///
/// Construct an owned value:
///
/// ```
/// use qyra_core::Value;
///
/// let value = Value::Text(String::from("hello"));
/// assert_eq!(value.as_str(), Some("hello"));
/// ```
///
/// Represent SQL NULL:
///
/// ```
/// use qyra_core::{DataType, Value};
///
/// assert_eq!(Value::null(), Value::Null(None));
/// assert_eq!(Value::typed_null(DataType::Text), Value::Null(Some(DataType::Text)));
/// ```
///
/// Convert owned and borrowed inputs:
///
/// ```
/// use qyra_core::Value;
///
/// let text = Value::from(String::from("hello"));
/// let bytes = Value::from(&[1_u8, 2, 3][..]);
/// assert_eq!(text.as_str(), Some("hello"));
/// assert_eq!(bytes.as_bytes(), Some(&[1, 2, 3][..]));
/// ```
///
/// Preserve intended types during optional conversion:
///
/// ```
/// use qyra_core::{DataType, Value};
///
/// assert_eq!(Value::from(Some(42_i32)), Value::Int32(42));
/// assert_eq!(Value::from(None::<i32>), Value::typed_null(DataType::Int32));
/// ```
///
/// Consume a matching value:
///
/// ```
/// use qyra_core::{Value, ValueConversionError};
///
/// let text = String::try_from(Value::from("hello"))?;
/// assert_eq!(text, "hello");
/// # Ok::<(), ValueConversionError>(())
/// ```
///
/// Reject incompatible extraction without casting:
///
/// ```
/// use qyra_core::{DataType, Value, ValueConversionError};
///
/// assert_eq!(
///     i64::try_from(Value::from(42_i32)),
///     Err(ValueConversionError::TypeMismatch {
///         expected: DataType::Int64,
///         actual: DataType::Int32,
///     }),
/// );
/// ```
///
/// Protect concrete payloads in diagnostics:
///
/// ```
/// use qyra_core::Value;
///
/// let value = Value::from("synthetic-secret");
/// assert_eq!(format!("{value:?}"), "Text(<redacted>)");
/// assert_eq!(format!("{value:#?}"), "Text(<redacted>)");
/// ```
///
/// Preserve ordinary floating-point equality:
///
/// ```
/// use qyra_core::Value;
///
/// let value = Value::from(f64::NAN);
/// assert_ne!(value, value.clone());
/// assert_eq!(Value::from(0.0_f64), Value::from(-0.0_f64));
/// ```
#[non_exhaustive]
#[derive(Clone, PartialEq)]
pub enum Value {
    Boolean(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    UInt8(u8),
    UInt16(u16),
    UInt32(u32),
    UInt64(u64),
    Float32(f32),
    Float64(f64),
    Text(String),
    Binary(Vec<u8>),
    Null(Option<DataType>),
}

impl Value {
    /// Constructs an untyped SQL NULL.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// assert_eq!(Value::null(), Value::Null(None));
    /// ```
    #[must_use]
    pub const fn null() -> Self {
        Self::Null(None)
    }

    /// Constructs a SQL NULL with the specified intended logical type.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{DataType, Value};
    ///
    /// assert_eq!(Value::typed_null(DataType::Text), Value::Null(Some(DataType::Text)));
    /// ```
    #[must_use]
    pub const fn typed_null(data_type: DataType) -> Self {
        Self::Null(Some(data_type))
    }

    /// Returns the concrete or intended logical type, if known.
    ///
    /// Untyped SQL NULL returns `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{DataType, Value};
    ///
    /// assert_eq!(Value::from(42_i32).data_type(), Some(DataType::Int32));
    /// assert_eq!(Value::typed_null(DataType::Text).data_type(), Some(DataType::Text));
    /// assert_eq!(Value::null().data_type(), None);
    /// ```
    #[must_use]
    pub const fn data_type(&self) -> Option<DataType> {
        match self {
            Self::Boolean(_) => Some(DataType::Boolean),
            Self::Int8(_) => Some(DataType::Int8),
            Self::Int16(_) => Some(DataType::Int16),
            Self::Int32(_) => Some(DataType::Int32),
            Self::Int64(_) => Some(DataType::Int64),
            Self::UInt8(_) => Some(DataType::UInt8),
            Self::UInt16(_) => Some(DataType::UInt16),
            Self::UInt32(_) => Some(DataType::UInt32),
            Self::UInt64(_) => Some(DataType::UInt64),
            Self::Float32(_) => Some(DataType::Float32),
            Self::Float64(_) => Some(DataType::Float64),
            Self::Text(_) => Some(DataType::Text),
            Self::Binary(_) => Some(DataType::Binary),
            Self::Null(data_type) => *data_type,
        }
    }

    /// Returns whether this value represents typed or untyped SQL NULL.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{DataType, Value};
    ///
    /// assert!(Value::null().is_null());
    /// assert!(Value::typed_null(DataType::Int32).is_null());
    /// assert!(!Value::from(0_i32).is_null());
    /// ```
    #[must_use]
    pub const fn is_null(&self) -> bool {
        matches!(self, Self::Null(_))
    }

    /// Returns whether this value represents SQL NULL with an intended type.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{DataType, Value};
    ///
    /// assert!(Value::typed_null(DataType::Text).is_typed_null());
    /// assert!(!Value::null().is_typed_null());
    /// ```
    #[must_use]
    pub const fn is_typed_null(&self) -> bool {
        matches!(self, Self::Null(Some(_)))
    }

    /// Returns whether this value represents SQL NULL without an intended type.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{DataType, Value};
    ///
    /// assert!(Value::null().is_untyped_null());
    /// assert!(!Value::typed_null(DataType::Binary).is_untyped_null());
    /// ```
    #[must_use]
    pub const fn is_untyped_null(&self) -> bool {
        matches!(self, Self::Null(None))
    }

    /// Returns the Boolean payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(true);
    /// assert_eq!(value.as_bool(), Some(true));
    /// assert_eq!(Value::null().as_bool(), None);
    /// ```
    #[must_use]
    pub const fn as_bool(&self) -> Option<bool> {
        if let Self::Boolean(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the signed 8-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(-8_i8);
    /// assert_eq!(value.as_i8(), Some(-8_i8));
    /// assert_eq!(Value::null().as_i8(), None);
    /// ```
    #[must_use]
    pub const fn as_i8(&self) -> Option<i8> {
        if let Self::Int8(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the signed 16-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(-16_i16);
    /// assert_eq!(value.as_i16(), Some(-16_i16));
    /// assert_eq!(Value::null().as_i16(), None);
    /// ```
    #[must_use]
    pub const fn as_i16(&self) -> Option<i16> {
        if let Self::Int16(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the signed 32-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(-32_i32);
    /// assert_eq!(value.as_i32(), Some(-32_i32));
    /// assert_eq!(Value::null().as_i32(), None);
    /// ```
    #[must_use]
    pub const fn as_i32(&self) -> Option<i32> {
        if let Self::Int32(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the signed 64-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(-64_i64);
    /// assert_eq!(value.as_i64(), Some(-64_i64));
    /// assert_eq!(Value::null().as_i64(), None);
    /// ```
    #[must_use]
    pub const fn as_i64(&self) -> Option<i64> {
        if let Self::Int64(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the unsigned 8-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(8_u8);
    /// assert_eq!(value.as_u8(), Some(8_u8));
    /// assert_eq!(Value::null().as_u8(), None);
    /// ```
    #[must_use]
    pub const fn as_u8(&self) -> Option<u8> {
        if let Self::UInt8(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the unsigned 16-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(16_u16);
    /// assert_eq!(value.as_u16(), Some(16_u16));
    /// assert_eq!(Value::null().as_u16(), None);
    /// ```
    #[must_use]
    pub const fn as_u16(&self) -> Option<u16> {
        if let Self::UInt16(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the unsigned 32-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(32_u32);
    /// assert_eq!(value.as_u32(), Some(32_u32));
    /// assert_eq!(Value::null().as_u32(), None);
    /// ```
    #[must_use]
    pub const fn as_u32(&self) -> Option<u32> {
        if let Self::UInt32(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the unsigned 64-bit integer payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(64_u64);
    /// assert_eq!(value.as_u64(), Some(64_u64));
    /// assert_eq!(Value::null().as_u64(), None);
    /// ```
    #[must_use]
    pub const fn as_u64(&self) -> Option<u64> {
        if let Self::UInt64(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the 32-bit floating-point number payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(1.25_f32);
    /// assert_eq!(value.as_f32().map(f32::to_bits), Some((1.25_f32).to_bits()));
    /// assert_eq!(Value::null().as_f32(), None);
    /// ```
    #[must_use]
    pub const fn as_f32(&self) -> Option<f32> {
        if let Self::Float32(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Returns the 64-bit floating-point number payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(-2.5_f64);
    /// assert_eq!(value.as_f64().map(f64::to_bits), Some((-2.5_f64).to_bits()));
    /// assert_eq!(Value::null().as_f64(), None);
    /// ```
    #[must_use]
    pub const fn as_f64(&self) -> Option<f64> {
        if let Self::Float64(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Borrows the UTF-8 text payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from("sample text");
    /// assert_eq!(value.as_str(), Some("sample text"));
    /// assert_eq!(Value::null().as_str(), None);
    /// ```
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        if let Self::Text(value) = self {
            Some(value.as_str())
        } else {
            None
        }
    }

    /// Borrows the binary payload if the stored variant matches.
    ///
    /// Returns `None` for any other variant, including typed and untyped
    /// SQL NULL. No conversion or coercion is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Value;
    ///
    /// let value = Value::from(vec![1_u8, 2, 3]);
    /// assert_eq!(value.as_bytes(), Some(&[1, 2, 3][..]));
    /// assert_eq!(Value::null().as_bytes(), None);
    /// ```
    #[must_use]
    pub fn as_bytes(&self) -> Option<&[u8]> {
        if let Self::Binary(value) = self {
            Some(value.as_slice())
        } else {
            None
        }
    }
}

impl Debug for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Boolean(_) => f.write_str("Boolean(<redacted>)"),
            Self::Int8(_) => f.write_str("Int8(<redacted>)"),
            Self::Int16(_) => f.write_str("Int16(<redacted>)"),
            Self::Int32(_) => f.write_str("Int32(<redacted>)"),
            Self::Int64(_) => f.write_str("Int64(<redacted>)"),
            Self::UInt8(_) => f.write_str("UInt8(<redacted>)"),
            Self::UInt16(_) => f.write_str("UInt16(<redacted>)"),
            Self::UInt32(_) => f.write_str("UInt32(<redacted>)"),
            Self::UInt64(_) => f.write_str("UInt64(<redacted>)"),
            Self::Float32(_) => f.write_str("Float32(<redacted>)"),
            Self::Float64(_) => f.write_str("Float64(<redacted>)"),
            Self::Text(_) => f.write_str("Text(<redacted>)"),
            Self::Binary(_) => f.write_str("Binary(<redacted>)"),
            Self::Null(null_type) => write!(f, "Null({null_type:?})"),
        }
    }
}

impl_value_from!(bool, Boolean);
impl_value_from!(i8, Int8);
impl_value_from!(i16, Int16);
impl_value_from!(i32, Int32);
impl_value_from!(i64, Int64);
impl_value_from!(u8, UInt8);
impl_value_from!(u16, UInt16);
impl_value_from!(u32, UInt32);
impl_value_from!(u64, UInt64);
impl_value_from!(f32, Float32);
impl_value_from!(f64, Float64);
impl_value_from!(String, Text);
impl_value_from!(Vec<u8>, Binary);

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<&[u8]> for Value {
    fn from(value: &[u8]) -> Self {
        Self::Binary(value.to_vec())
    }
}

impl_value_from_option!(bool, Boolean);
impl_value_from_option!(i8, Int8);
impl_value_from_option!(i16, Int16);
impl_value_from_option!(i32, Int32);
impl_value_from_option!(i64, Int64);
impl_value_from_option!(u8, UInt8);
impl_value_from_option!(u16, UInt16);
impl_value_from_option!(u32, UInt32);
impl_value_from_option!(u64, UInt64);
impl_value_from_option!(f32, Float32);
impl_value_from_option!(f64, Float64);
impl_value_from_option!(String, Text);
impl_value_from_option!(Vec<u8>, Binary);

impl_value_try_from!(bool, Boolean);
impl_value_try_from!(i8, Int8);
impl_value_try_from!(i16, Int16);
impl_value_try_from!(i32, Int32);
impl_value_try_from!(i64, Int64);
impl_value_try_from!(u8, UInt8);
impl_value_try_from!(u16, UInt16);
impl_value_try_from!(u32, UInt32);
impl_value_try_from!(u64, UInt64);
impl_value_try_from!(f32, Float32);
impl_value_try_from!(f64, Float64);
impl_value_try_from!(String, Text);
impl_value_try_from!(Vec<u8>, Binary);

/// An error returned when consuming extraction cannot produce the requested type.
///
/// SQL NULL always produces [`Self::UnexpectedNull`], even when its intended
/// type matches the requested type. Other incompatible values produce
/// [`Self::TypeMismatch`]. The error retains only logical type metadata, not
/// the original payload.
///
/// # Examples
///
/// ```
/// use qyra_core::{DataType, Value, ValueConversionError};
///
/// let error = ValueConversionError::TypeMismatch {
///     expected: DataType::Int32,
///     actual: DataType::Text,
/// };
/// assert_eq!(i32::try_from(Value::from("42")), Err(error));
/// assert_eq!(error.to_string(), "expected int32, found text");
/// ```
///
/// ```
/// use qyra_core::{DataType, ValueConversionError};
///
/// let error = ValueConversionError::UnexpectedNull {
///     expected: DataType::Int32,
///     null_type: Some(DataType::Text),
/// };
/// assert_eq!(error.to_string(), "expected int32, found SQL NULL (intended type: text)");
/// let error = ValueConversionError::UnexpectedNull {
///     expected: DataType::Int32,
///     null_type: None,
/// };
/// assert_eq!(error.to_string(), "expected int32, found untyped SQL NULL");
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueConversionError {
    TypeMismatch {
        expected: DataType,
        actual: DataType,
    },
    UnexpectedNull {
        expected: DataType,
        null_type: Option<DataType>,
    },
}

impl Display for ValueConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::TypeMismatch { expected, actual } => {
                write!(f, "expected {expected}, found {actual}")
            }
            Self::UnexpectedNull {
                expected,
                null_type: Some(null_type),
            } => {
                write!(
                    f,
                    "expected {expected}, found SQL NULL (intended type: {null_type})"
                )
            }
            Self::UnexpectedNull {
                expected,
                null_type: None,
            } => {
                write!(f, "expected {expected}, found untyped SQL NULL")
            }
        }
    }
}

impl Error for ValueConversionError {}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use crate::datatype::DataType;
    use crate::value::Value;
    use crate::value::ValueConversionError;

    fn sample_values() -> [(Value, DataType); 13] {
        [
            (Value::Boolean(true), DataType::Boolean),
            (Value::Int8(-8_i8), DataType::Int8),
            (Value::Int16(-16_i16), DataType::Int16),
            (Value::Int32(-32_i32), DataType::Int32),
            (Value::Int64(-64_i64), DataType::Int64),
            (Value::UInt8(8_u8), DataType::UInt8),
            (Value::UInt16(16_u16), DataType::UInt16),
            (Value::UInt32(32_u32), DataType::UInt32),
            (Value::UInt64(64_u64), DataType::UInt64),
            (Value::Float32(1.25_f32), DataType::Float32),
            (Value::Float64(-2.5_f64), DataType::Float64),
            (Value::Text(String::from("sample text")), DataType::Text),
            (Value::Binary(vec![1_u8, 2, 3]), DataType::Binary),
        ]
    }

    fn assert_error_traits<T: Error + Send + Sync + 'static>(_: &T) {}

    fn assert_conversion_errors<T: TryFrom<Value, Error = ValueConversionError>>(
        expected: DataType,
    ) {
        for (value, actual) in sample_values() {
            if actual != expected {
                assert_eq!(
                    T::try_from(value).err(),
                    Some(ValueConversionError::TypeMismatch { expected, actual }),
                );
            }

            assert_eq!(
                T::try_from(Value::typed_null(actual)).err(),
                Some(ValueConversionError::UnexpectedNull {
                    expected,
                    null_type: Some(actual),
                }),
            );
        }

        assert_eq!(
            T::try_from(Value::null()).err(),
            Some(ValueConversionError::UnexpectedNull {
                expected,
                null_type: None,
            }),
        );
    }

    #[test]
    fn identifies_concrete_value_data_types() {
        for (value, expected) in sample_values() {
            assert_eq!(value.data_type(), Some(expected));
        }
    }

    #[test]
    fn constructs_untyped_null() {
        assert_eq!(Value::null(), Value::Null(None));
    }

    #[test]
    fn constructs_typed_null() {
        for (_, data_type) in sample_values() {
            assert_eq!(Value::typed_null(data_type), Value::Null(Some(data_type)));
        }
    }

    #[test]
    fn preserves_typed_null_data_types() {
        for (_, data_type) in sample_values() {
            assert_eq!(Value::typed_null(data_type).data_type(), Some(data_type));
        }
    }

    #[test]
    fn untyped_null_has_no_data_type() {
        assert_eq!(Value::null().data_type(), None);
    }

    #[test]
    fn identifies_null_values() {
        assert!(Value::null().is_null());
        for (value, data_type) in sample_values() {
            assert!(!value.is_null());
            assert!(Value::typed_null(data_type).is_null());
        }
    }

    #[test]
    fn identifies_typed_null_values() {
        assert!(!Value::null().is_typed_null());
        for (value, data_type) in sample_values() {
            assert!(!value.is_typed_null());
            assert!(Value::typed_null(data_type).is_typed_null());
        }
    }

    #[test]
    fn identifies_untyped_null_values() {
        assert!(Value::null().is_untyped_null());
        for (value, data_type) in sample_values() {
            assert!(!value.is_untyped_null());
            assert!(!Value::typed_null(data_type).is_untyped_null());
        }
    }

    #[test]
    fn distinguishes_empty_and_zero_values_from_null() {
        let values = [
            Value::from(false),
            Value::from(0_i8),
            Value::from(0_i16),
            Value::from(0_i32),
            Value::from(0_i64),
            Value::from(0_u8),
            Value::from(0_u16),
            Value::from(0_u32),
            Value::from(0_u64),
            Value::from(0.0_f32),
            Value::from(0.0_f64),
            Value::from(String::new()),
            Value::from(Vec::<u8>::new()),
        ];
        for value in values {
            assert!(!value.is_null());
            assert!(!value.is_typed_null());
            assert!(!value.is_untyped_null());
            assert!(value.data_type().is_some());
        }
    }

    #[test]
    fn converts_boolean_values() {
        assert_eq!(Value::from(true), Value::Boolean(true));
        assert_eq!(Value::from(false), Value::Boolean(false));
    }

    #[test]
    fn converts_signed_integer_values() {
        assert_eq!(Value::from(-8_i8), Value::Int8(-8_i8));
        assert_eq!(Value::from(-16_i16), Value::Int16(-16_i16));
        assert_eq!(Value::from(-32_i32), Value::Int32(-32_i32));
        assert_eq!(Value::from(-64_i64), Value::Int64(-64_i64));
    }

    #[test]
    fn converts_unsigned_integer_values() {
        assert_eq!(Value::from(8_u8), Value::UInt8(8_u8));
        assert_eq!(Value::from(16_u16), Value::UInt16(16_u16));
        assert_eq!(Value::from(32_u32), Value::UInt32(32_u32));
        assert_eq!(Value::from(64_u64), Value::UInt64(64_u64));
    }

    #[test]
    fn converts_floating_point_values() {
        assert_eq!(Value::from(1.25_f32), Value::Float32(1.25_f32));
        assert_eq!(Value::from(-2.5_f64), Value::Float64(-2.5_f64));
    }

    #[test]
    fn converts_owned_text_and_binary_values() {
        assert_eq!(
            Value::from(String::from("sample text")),
            Value::Text(String::from("sample text")),
        );
        assert_eq!(
            Value::from(vec![1_u8, 2, 3]),
            Value::Binary(vec![1_u8, 2, 3])
        );
    }

    #[test]
    fn converts_borrowed_text_and_binary_values() {
        let mut text = String::from("sample text");
        let mut bytes = vec![1_u8, 2, 3];
        let value = Value::from(text.as_str());
        let result = Value::from(bytes.as_slice());
        text.clear();
        bytes.clear();
        assert_eq!(value, Value::Text(String::from("sample text")));
        assert_eq!(result, Value::Binary(vec![1, 2, 3]));
    }

    #[test]
    fn converts_present_optional_values() {
        assert_eq!(Value::from(Some(true)), Value::Boolean(true));
        assert_eq!(Value::from(Some(-8_i8)), Value::Int8(-8_i8));
        assert_eq!(Value::from(Some(-16_i16)), Value::Int16(-16_i16));
        assert_eq!(Value::from(Some(-32_i32)), Value::Int32(-32_i32));
        assert_eq!(Value::from(Some(-64_i64)), Value::Int64(-64_i64));
        assert_eq!(Value::from(Some(8_u8)), Value::UInt8(8_u8));
        assert_eq!(Value::from(Some(16_u16)), Value::UInt16(16_u16));
        assert_eq!(Value::from(Some(32_u32)), Value::UInt32(32_u32));
        assert_eq!(Value::from(Some(64_u64)), Value::UInt64(64_u64));
        assert_eq!(Value::from(Some(1.25_f32)), Value::Float32(1.25_f32));
        assert_eq!(Value::from(Some(-2.5_f64)), Value::Float64(-2.5_f64));
        assert_eq!(
            Value::from(Some(String::from("sample text"))),
            Value::Text(String::from("sample text")),
        );
        assert_eq!(
            Value::from(Some(vec![1_u8, 2, 3])),
            Value::Binary(vec![1_u8, 2, 3])
        );
    }

    #[test]
    fn converts_absent_optional_values_to_typed_null() {
        assert_eq!(
            Value::from(None::<bool>),
            Value::Null(Some(DataType::Boolean))
        );
        assert_eq!(Value::from(None::<i8>), Value::Null(Some(DataType::Int8)));
        assert_eq!(Value::from(None::<i16>), Value::Null(Some(DataType::Int16)));
        assert_eq!(Value::from(None::<i32>), Value::Null(Some(DataType::Int32)));
        assert_eq!(Value::from(None::<i64>), Value::Null(Some(DataType::Int64)));
        assert_eq!(Value::from(None::<u8>), Value::Null(Some(DataType::UInt8)));
        assert_eq!(
            Value::from(None::<u16>),
            Value::Null(Some(DataType::UInt16))
        );
        assert_eq!(
            Value::from(None::<u32>),
            Value::Null(Some(DataType::UInt32))
        );
        assert_eq!(
            Value::from(None::<u64>),
            Value::Null(Some(DataType::UInt64))
        );
        assert_eq!(
            Value::from(None::<f32>),
            Value::Null(Some(DataType::Float32))
        );
        assert_eq!(
            Value::from(None::<f64>),
            Value::Null(Some(DataType::Float64))
        );
        assert_eq!(
            Value::from(None::<String>),
            Value::Null(Some(DataType::Text))
        );
        assert_eq!(
            Value::from(None::<Vec<u8>>),
            Value::Null(Some(DataType::Binary))
        );
    }

    #[test]
    fn extracts_boolean_value() {
        let value = Value::Boolean(true);
        assert_eq!(value.as_bool(), Some(true));
    }

    #[test]
    fn extracts_i8_value() {
        let value = Value::Int8(-8_i8);
        assert_eq!(value.as_i8(), Some(-8_i8));
    }

    #[test]
    fn extracts_i16_value() {
        let value = Value::Int16(-16_i16);
        assert_eq!(value.as_i16(), Some(-16_i16));
    }

    #[test]
    fn extracts_i32_value() {
        let value = Value::Int32(-32_i32);
        assert_eq!(value.as_i32(), Some(-32_i32));
    }

    #[test]
    fn extracts_i64_value() {
        let value = Value::Int64(-64_i64);
        assert_eq!(value.as_i64(), Some(-64_i64));
    }

    #[test]
    fn extracts_u8_value() {
        let value = Value::UInt8(8_u8);
        assert_eq!(value.as_u8(), Some(8_u8));
    }

    #[test]
    fn extracts_u16_value() {
        let value = Value::UInt16(16_u16);
        assert_eq!(value.as_u16(), Some(16_u16));
    }

    #[test]
    fn extracts_u32_value() {
        let value = Value::UInt32(32_u32);
        assert_eq!(value.as_u32(), Some(32_u32));
    }

    #[test]
    fn extracts_u64_value() {
        let value = Value::UInt64(64_u64);
        assert_eq!(value.as_u64(), Some(64_u64));
    }

    #[test]
    fn extracts_f32_value() {
        let value = Value::Float32(1.25_f32);
        assert_eq!(value.as_f32().map(f32::to_bits), Some((1.25_f32).to_bits()));
    }

    #[test]
    fn extracts_f64_value() {
        let value = Value::Float64(-2.5_f64);
        assert_eq!(value.as_f64().map(f64::to_bits), Some((-2.5_f64).to_bits()));
    }

    #[test]
    fn borrows_text_value() {
        let value = Value::Text(String::from("sample text"));
        assert_eq!(value.as_str(), Some("sample text"));
    }

    #[test]
    fn borrows_binary_value() {
        let value = Value::Binary(vec![1, 2, 3]);
        assert_eq!(value.as_bytes(), Some(&[1, 2, 3][..]));
    }

    #[test]
    fn rejects_mismatched_borrowed_extractions() {
        for (value, data_type) in sample_values() {
            if data_type != DataType::Boolean {
                assert!(value.as_bool().is_none());
            }
            if data_type != DataType::Int8 {
                assert!(value.as_i8().is_none());
            }
            if data_type != DataType::Int16 {
                assert!(value.as_i16().is_none());
            }
            if data_type != DataType::Int32 {
                assert!(value.as_i32().is_none());
            }
            if data_type != DataType::Int64 {
                assert!(value.as_i64().is_none());
            }
            if data_type != DataType::UInt8 {
                assert!(value.as_u8().is_none());
            }
            if data_type != DataType::UInt16 {
                assert!(value.as_u16().is_none());
            }
            if data_type != DataType::UInt32 {
                assert!(value.as_u32().is_none());
            }
            if data_type != DataType::UInt64 {
                assert!(value.as_u64().is_none());
            }
            if data_type != DataType::Float32 {
                assert!(value.as_f32().is_none());
            }
            if data_type != DataType::Float64 {
                assert!(value.as_f64().is_none());
            }
            if data_type != DataType::Text {
                assert!(value.as_str().is_none());
            }
            if data_type != DataType::Binary {
                assert!(value.as_bytes().is_none());
            }
        }
    }

    #[test]
    fn rejects_null_borrowed_extractions() {
        let values = sample_values()
            .into_iter()
            .map(|(_, data_type)| Value::typed_null(data_type))
            .chain(std::iter::once(Value::null()));

        for value in values {
            assert!(value.as_bool().is_none());
            assert!(value.as_i8().is_none());
            assert!(value.as_i16().is_none());
            assert!(value.as_i32().is_none());
            assert!(value.as_i64().is_none());
            assert!(value.as_u8().is_none());
            assert!(value.as_u16().is_none());
            assert!(value.as_u32().is_none());
            assert!(value.as_u64().is_none());
            assert!(value.as_f32().is_none());
            assert!(value.as_f64().is_none());
            assert!(value.as_str().is_none());
            assert!(value.as_bytes().is_none());
        }
    }

    #[test]
    fn consumes_boolean_value() {
        assert_eq!(bool::try_from(Value::Boolean(true)), Ok(true));
    }

    #[test]
    fn consumes_signed_integer_values() {
        assert_eq!(i8::try_from(Value::Int8(-8_i8)), Ok(-8_i8));
        assert_eq!(i16::try_from(Value::Int16(-16_i16)), Ok(-16_i16));
        assert_eq!(i32::try_from(Value::Int32(-32_i32)), Ok(-32_i32));
        assert_eq!(i64::try_from(Value::Int64(-64_i64)), Ok(-64_i64));
    }

    #[test]
    fn consumes_unsigned_integer_values() {
        assert_eq!(u8::try_from(Value::UInt8(8_u8)), Ok(8_u8));
        assert_eq!(u16::try_from(Value::UInt16(16_u16)), Ok(16_u16));
        assert_eq!(u32::try_from(Value::UInt32(32_u32)), Ok(32_u32));
        assert_eq!(u64::try_from(Value::UInt64(64_u64)), Ok(64_u64));
    }

    #[test]
    fn consumes_floating_point_values() {
        assert_eq!(
            f32::try_from(Value::Float32(1.25_f32)).map(f32::to_bits),
            Ok((1.25_f32).to_bits()),
        );
        assert_eq!(
            f64::try_from(Value::Float64(-2.5_f64)).map(f64::to_bits),
            Ok((-2.5_f64).to_bits()),
        );
    }

    #[test]
    fn consumes_text_value() {
        assert_eq!(
            String::try_from(Value::Text(String::from("sample text"))),
            Ok(String::from("sample text")),
        );
    }

    #[test]
    fn consumes_binary_value() {
        assert_eq!(
            Vec::<u8>::try_from(Value::Binary(vec![1_u8, 2, 3])),
            Ok(vec![1_u8, 2, 3])
        );
    }

    #[test]
    fn rejects_invalid_consuming_extractions() {
        assert_conversion_errors::<bool>(DataType::Boolean);
        assert_conversion_errors::<i8>(DataType::Int8);
        assert_conversion_errors::<i16>(DataType::Int16);
        assert_conversion_errors::<i32>(DataType::Int32);
        assert_conversion_errors::<i64>(DataType::Int64);
        assert_conversion_errors::<u8>(DataType::UInt8);
        assert_conversion_errors::<u16>(DataType::UInt16);
        assert_conversion_errors::<u32>(DataType::UInt32);
        assert_conversion_errors::<u64>(DataType::UInt64);
        assert_conversion_errors::<f32>(DataType::Float32);
        assert_conversion_errors::<f64>(DataType::Float64);
        assert_conversion_errors::<String>(DataType::Text);
        assert_conversion_errors::<Vec<u8>>(DataType::Binary);
    }

    #[test]
    fn preserves_signed_integer_boundaries() {
        for input in [i8::MIN, i8::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_i8(), Some(input));
            assert_eq!(i8::try_from(value), Ok(input));
        }

        for input in [i16::MIN, i16::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_i16(), Some(input));
            assert_eq!(i16::try_from(value), Ok(input));
        }

        for input in [i32::MIN, i32::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_i32(), Some(input));
            assert_eq!(i32::try_from(value), Ok(input));
        }

        for input in [i64::MIN, i64::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_i64(), Some(input));
            assert_eq!(i64::try_from(value), Ok(input));
        }
    }

    #[test]
    fn preserves_unsigned_integer_boundaries() {
        for input in [u8::MIN, u8::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_u8(), Some(input));
            assert_eq!(u8::try_from(value), Ok(input));
        }

        for input in [u16::MIN, u16::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_u16(), Some(input));
            assert_eq!(u16::try_from(value), Ok(input));
        }

        for input in [u32::MIN, u32::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_u32(), Some(input));
            assert_eq!(u32::try_from(value), Ok(input));
        }

        for input in [u64::MIN, u64::MAX] {
            let value = Value::from(input);
            assert_eq!(value.as_u64(), Some(input));
            assert_eq!(u64::try_from(value), Ok(input));
        }
    }

    #[test]
    fn preserves_floating_point_nan() {
        let value = Value::from(f32::from_bits(0x7fc0_1234));
        let cloned = value.clone();
        assert_ne!(value, cloned);
        assert_eq!(value.as_f32().map(f32::is_nan), Some(true));
        assert_eq!(f32::try_from(value).map(f32::to_bits), Ok(0x7fc0_1234));

        let value = Value::from(f64::from_bits(0x7ff8_0000_0000_1234));
        let cloned = value.clone();
        assert_ne!(value, cloned);
        assert_eq!(value.as_f64().map(f64::is_nan), Some(true));
        assert_eq!(
            f64::try_from(value).map(f64::to_bits),
            Ok(0x7ff8_0000_0000_1234)
        );
    }

    #[test]
    fn preserves_floating_point_infinity() {
        for input in [f32::INFINITY, f32::NEG_INFINITY] {
            let value = Value::from(input);
            assert_eq!(value.as_f32().map(f32::is_infinite), Some(true));
            assert_eq!(value.as_f32().map(f32::to_bits), Some(input.to_bits()));
            assert_eq!(f32::try_from(value).map(f32::to_bits), Ok(input.to_bits()));
        }

        for input in [f64::INFINITY, f64::NEG_INFINITY] {
            let value = Value::from(input);
            assert_eq!(value.as_f64().map(f64::is_infinite), Some(true));
            assert_eq!(value.as_f64().map(f64::to_bits), Some(input.to_bits()));
            assert_eq!(f64::try_from(value).map(f64::to_bits), Ok(input.to_bits()));
        }
    }

    #[test]
    fn preserves_floating_point_signed_zero() {
        for input in [0.0_f32, -0.0_f32] {
            let value = Value::from(input);
            assert_eq!(value.as_f32().map(f32::to_bits), Some(input.to_bits()));
            assert_eq!(f32::try_from(value).map(f32::to_bits), Ok(input.to_bits()));
        }
        assert_eq!(Value::from(0.0_f32), Value::from(-0.0_f32));

        for input in [0.0_f64, -0.0_f64] {
            let value = Value::from(input);
            assert_eq!(value.as_f64().map(f64::to_bits), Some(input.to_bits()));
            assert_eq!(f64::try_from(value).map(f64::to_bits), Ok(input.to_bits()));
        }
        assert_eq!(Value::from(0.0_f64), Value::from(-0.0_f64));
    }

    #[test]
    fn preserves_floating_point_subnormal_values() {
        for input in [f32::from_bits(1), -f32::from_bits(1)] {
            let value = Value::from(input);
            assert_eq!(value.as_f32().map(f32::is_subnormal), Some(true));
            assert_eq!(value.as_f32().map(f32::to_bits), Some(input.to_bits()));
            assert_eq!(f32::try_from(value).map(f32::to_bits), Ok(input.to_bits()));
        }

        for input in [f64::from_bits(1), -f64::from_bits(1)] {
            let value = Value::from(input);
            assert_eq!(value.as_f64().map(f64::is_subnormal), Some(true));
            assert_eq!(value.as_f64().map(f64::to_bits), Some(input.to_bits()));
            assert_eq!(f64::try_from(value).map(f64::to_bits), Ok(input.to_bits()));
        }
    }

    #[test]
    fn preserves_owned_text_allocation() -> Result<(), ValueConversionError> {
        for input in [false, true] {
            let mut text = String::with_capacity(64);
            text.push_str("sample text");
            let pointer = text.as_ptr();
            let capacity = text.capacity();
            let value = if input {
                Value::from(Some(text))
            } else {
                Value::from(text)
            };
            assert_eq!(value.as_str().map(str::as_ptr), Some(pointer));
            let text = String::try_from(value)?;
            assert_eq!(text.as_ptr(), pointer);
            assert_eq!(text.capacity(), capacity);
            assert_eq!(text, "sample text");
        }
        Ok(())
    }

    #[test]
    fn preserves_owned_binary_allocation() -> Result<(), ValueConversionError> {
        for input in [false, true] {
            let mut bytes = Vec::with_capacity(64);
            bytes.extend_from_slice(&[1_u8, 2, 3]);
            let pointer = bytes.as_ptr();
            let capacity = bytes.capacity();
            let value = if input {
                Value::from(Some(bytes))
            } else {
                Value::from(bytes)
            };
            assert_eq!(value.as_bytes().map(<[u8]>::as_ptr), Some(pointer));
            let bytes = Vec::<u8>::try_from(value)?;
            assert_eq!(bytes.as_ptr(), pointer);
            assert_eq!(bytes.capacity(), capacity);
            assert_eq!(bytes, [1, 2, 3]);
        }
        Ok(())
    }

    #[test]
    fn compares_concrete_values_structurally() {
        for (left, data_type) in sample_values() {
            for (right, expected) in sample_values() {
                assert_eq!(left == right, data_type == expected);
            }
        }
        assert_ne!(Value::Boolean(true), Value::Boolean(false));
        assert_ne!(Value::Int32(1), Value::Int32(2));
        assert_ne!(Value::UInt32(1), Value::UInt32(2));
        assert_ne!(Value::Float32(1.0), Value::Float32(2.0));
        assert_ne!(Value::Float64(1.0), Value::Float64(2.0));
        assert_ne!(Value::Float32(1.0), Value::Float64(1.0));
        assert_ne!(Value::from("left"), Value::from("right"));
        assert_ne!(Value::from(vec![1_u8]), Value::from(vec![2_u8]));
    }

    #[test]
    fn compares_null_values_structurally() {
        assert_eq!(Value::null(), Value::Null(None));
        for (value, data_type) in sample_values() {
            assert_ne!(value, Value::typed_null(data_type));
            assert_ne!(Value::null(), Value::typed_null(data_type));
            for (_, expected) in sample_values() {
                assert_eq!(
                    Value::typed_null(data_type) == Value::typed_null(expected),
                    data_type == expected,
                );
            }
        }
    }

    #[test]
    fn clones_owned_values_independently() -> Result<(), ValueConversionError> {
        let value = Value::from("sample text");
        let cloned = value.clone();
        assert_eq!(value, cloned);
        assert_ne!(
            value.as_str().map(str::as_ptr),
            cloned.as_str().map(str::as_ptr)
        );
        let mut text = String::try_from(cloned)?;
        text.clear();
        assert_eq!(value.as_str(), Some("sample text"));

        let value = Value::from(vec![1_u8, 2, 3]);
        let cloned = value.clone();
        assert_eq!(value, cloned);
        assert_ne!(
            value.as_bytes().map(<[u8]>::as_ptr),
            cloned.as_bytes().map(<[u8]>::as_ptr)
        );
        let mut bytes = Vec::<u8>::try_from(cloned)?;
        bytes.clear();
        assert_eq!(value.as_bytes(), Some(&[1, 2, 3][..]));
        Ok(())
    }

    #[test]
    fn displays_type_mismatch_error_message() {
        let error = ValueConversionError::TypeMismatch {
            expected: DataType::Int32,
            actual: DataType::Text,
        };
        assert_eq!(error.to_string(), "expected int32, found text");
    }

    #[test]
    fn displays_typed_null_error_message() {
        let error = ValueConversionError::UnexpectedNull {
            expected: DataType::Int32,
            null_type: Some(DataType::Text),
        };
        assert_eq!(
            error.to_string(),
            "expected int32, found SQL NULL (intended type: text)"
        );
        let error = ValueConversionError::UnexpectedNull {
            expected: DataType::Int32,
            null_type: Some(DataType::Int32),
        };
        assert_eq!(
            error.to_string(),
            "expected int32, found SQL NULL (intended type: int32)"
        );
    }

    #[test]
    fn displays_untyped_null_error_message() {
        let error = ValueConversionError::UnexpectedNull {
            expected: DataType::Int32,
            null_type: None,
        };
        assert_eq!(error.to_string(), "expected int32, found untyped SQL NULL");
    }

    #[test]
    fn supports_standard_error_contract() {
        assert_error_traits(&ValueConversionError::TypeMismatch {
            expected: DataType::Int32,
            actual: DataType::Text,
        });
        assert_error_traits(&ValueConversionError::UnexpectedNull {
            expected: DataType::Int32,
            null_type: None,
        });
    }

    #[test]
    fn supports_conversion_error_value_semantics() {
        let cases = [
            ValueConversionError::TypeMismatch {
                expected: DataType::Int32,
                actual: DataType::Text,
            },
            ValueConversionError::UnexpectedNull {
                expected: DataType::Int32,
                null_type: Some(DataType::Text),
            },
            ValueConversionError::UnexpectedNull {
                expected: DataType::Int32,
                null_type: None,
            },
        ];
        for error in cases {
            let value = error;
            let cloned = <ValueConversionError as Clone>::clone;
            let cloned = cloned(&error);
            assert_eq!(value, error);
            assert_eq!(cloned, error);
        }
        assert_ne!(cases[0], cases[1]);
        assert_ne!(cases[0], cases[2]);
        assert_ne!(cases[1], cases[2]);
    }

    #[test]
    fn conversion_errors_have_no_source() {
        let cases = [
            ValueConversionError::TypeMismatch {
                expected: DataType::Int32,
                actual: DataType::Text,
            },
            ValueConversionError::UnexpectedNull {
                expected: DataType::Int32,
                null_type: Some(DataType::Text),
            },
            ValueConversionError::UnexpectedNull {
                expected: DataType::Int32,
                null_type: None,
            },
        ];
        for error in cases {
            assert!(error.source().is_none());
        }
    }

    #[test]
    fn conversion_errors_do_not_expose_payloads() {
        let input = "SYNTHETIC-SECRET";
        let cases = [
            (Value::from(input), DataType::Text),
            (Value::from(input.as_bytes()), DataType::Binary),
            (Value::from(987_654_321_i64), DataType::Int64),
        ];
        for (value, actual) in cases {
            let result = i32::try_from(value);
            let expected = ValueConversionError::TypeMismatch {
                expected: DataType::Int32,
                actual,
            };
            assert_eq!(result, Err(expected));
            assert_eq!(
                result.err().map(|error| error.to_string()),
                Some(format!("expected int32, found {actual}")),
            );
            let display = expected.to_string();
            assert!(!display.contains(input));
            assert!(!display.contains("987654321"));
            assert!(!format!("{result:?}").contains(input));
            assert!(!format!("{result:#?}").contains(input));
            assert!(!format!("{result:?}").contains("987654321"));
            assert!(!format!("{result:#?}").contains("987654321"));
        }
    }

    #[test]
    fn redacts_all_concrete_value_payloads() {
        assert_eq!(format!("{:?}", Value::Boolean(true)), "Boolean(<redacted>)");
        assert_eq!(format!("{:?}", Value::Int8(-8_i8)), "Int8(<redacted>)");
        assert_eq!(format!("{:?}", Value::Int16(-16_i16)), "Int16(<redacted>)");
        assert_eq!(format!("{:?}", Value::Int32(-32_i32)), "Int32(<redacted>)");
        assert_eq!(format!("{:?}", Value::Int64(-64_i64)), "Int64(<redacted>)");
        assert_eq!(format!("{:?}", Value::UInt8(8_u8)), "UInt8(<redacted>)");
        assert_eq!(format!("{:?}", Value::UInt16(16_u16)), "UInt16(<redacted>)");
        assert_eq!(format!("{:?}", Value::UInt32(32_u32)), "UInt32(<redacted>)");
        assert_eq!(format!("{:?}", Value::UInt64(64_u64)), "UInt64(<redacted>)");
        assert_eq!(
            format!("{:?}", Value::Float32(1.25_f32)),
            "Float32(<redacted>)"
        );
        assert_eq!(
            format!("{:?}", Value::Float64(-2.5_f64)),
            "Float64(<redacted>)"
        );
        assert_eq!(
            format!("{:?}", Value::Text(String::from("sample text"))),
            "Text(<redacted>)"
        );
        assert_eq!(
            format!("{:?}", Value::Binary(vec![1_u8, 2, 3])),
            "Binary(<redacted>)"
        );
    }

    #[test]
    fn displays_typed_null_debug_metadata() {
        for (_, data_type) in sample_values() {
            assert_eq!(
                format!("{:?}", Value::typed_null(data_type)),
                format!("Null(Some({data_type:?}))"),
            );
        }
    }

    #[test]
    fn displays_untyped_null_debug_metadata() {
        assert_eq!(format!("{:?}", Value::null()), "Null(None)");
    }

    #[test]
    fn redacts_payloads_under_alternate_debug() {
        for (value, data_type) in sample_values() {
            assert_eq!(format!("{value:#?}"), format!("{data_type:?}(<redacted>)"));
            assert_eq!(
                format!("{:#?}", Value::typed_null(data_type)),
                format!("Null(Some({data_type:?}))"),
            );
        }
        assert_eq!(format!("{:#?}", Value::null()), "Null(None)");
    }

    #[test]
    fn redacts_payloads_inside_debug_collections() {
        let values = [
            Value::from("SYNTHETIC-SECRET"),
            Value::from(vec![231_u8, 232]),
            Value::from(987_654_321_i64),
        ];
        let debug = format!("{values:?}");
        let alternate_debug = format!("{values:#?}");
        assert_eq!(
            debug,
            "[Text(<redacted>), Binary(<redacted>), Int64(<redacted>)]"
        );
        assert_eq!(
            alternate_debug,
            "[\n    Text(<redacted>),\n    Binary(<redacted>),\n    Int64(<redacted>),\n]",
        );
    }
}
