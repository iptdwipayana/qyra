//! Ordered SQL bind parameter representation.
//!
//! This module provides an owned collection of database values used as SQL
//! bind parameters. Parameter collections preserve insertion order, duplicate
//! values, and typed and untyped SQL NULL representations independently of
//! SQL dialects and placeholder syntax.
//!
//! # Examples
//!
//! ```
//! use qyra_core::parameter::Parameters;
//! use qyra_core::Value;
//!
//! let mut parameters = Parameters::new();
//! parameters.push(42_i32);
//! parameters.push("Qyra");
//! assert_eq!(parameters.as_slice(), &[Value::Int32(42), Value::from("Qyra")]);
//! ```

use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::slice;
use std::vec;

use crate::value::Value;

/// An owned, ordered collection of SQL bind parameter values.
///
/// Values are stored in insertion order, including duplicates and both forms
/// of SQL NULL. Equality compares the values and their order, not the allocated
/// capacity, and follows [`Value`]'s floating-point equality semantics.
///
/// Debug formatting reveals only the number of parameters. This does not
/// encrypt the stored data or guarantee secure memory erasure. Placeholder
/// generation, validation, and backend-specific encoding are outside this type's
/// responsibilities.
///
/// # Examples
///
/// ```
/// use qyra_core::{Parameters, Value};
///
/// let mut parameters = Parameters::new();
/// parameters.push("synthetic-secret");
/// parameters.push(7_i32);
/// parameters.push(7_i32);
/// assert_eq!(parameters.get(1), Some(&Value::Int32(7)));
/// assert_eq!(format!("{parameters:?}"), "Parameters { len: 3 }");
/// ```
///
/// Convert an owned vector without cloning its values:
///
/// ```
/// use qyra_core::{Parameters, Value};
///
/// let values = vec![Value::from(42_i32), Value::null()];
/// let parameters = Parameters::from(values);
/// let values: Vec<Value> = parameters.into();
/// assert_eq!(values, vec![Value::Int32(42), Value::null()]);
/// ```
///
/// Collect and extend using supported Rust input types:
///
/// ```
/// use qyra_core::{Parameters, Value};
///
/// let mut parameters: Parameters = [1_i32, 2].into_iter().collect();
/// parameters.extend([Some(3_i32), None]);
/// assert_eq!(parameters.len(), 4);
/// assert_eq!(parameters.get(2), Some(&Value::Int32(3)));
/// assert!(parameters.get(3).is_some_and(Value::is_typed_null));
/// ```
///
/// Consuming iteration transfers ownership of each value:
///
/// ```
/// use qyra_core::{Parameters, Value};
///
/// let parameters: Parameters = [1_i32, 2].into_iter().collect();
/// let values: Vec<Value> = parameters.into_iter().collect();
/// assert_eq!(values, vec![Value::Int32(1), Value::Int32(2)]);
/// ```
///
/// Borrowed iteration leaves the collection intact:
///
/// ```
/// use qyra_core::{Parameters, Value};
///
/// let parameters: Parameters = [1_i32, 2].into_iter().collect();
/// let values: Vec<&Value> = IntoIterator::into_iter(&parameters).collect();
/// assert_eq!(values, vec![&Value::Int32(1), &Value::Int32(2)]);
/// assert_eq!(parameters.len(), 2);
/// ```
#[derive(Clone, Default, PartialEq)]
pub struct Parameters {
    values: Vec<Value>,
}

impl Parameters {
    /// Constructs an empty parameter collection without allocating storage.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Parameters;
    ///
    /// let parameters = Parameters::new();
    /// assert!(parameters.is_empty());
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self { values: Vec::new() }
    }

    /// Constructs an empty collection with capacity for at least `capacity`
    /// parameters. No parameter values are inserted.
    ///
    /// # Panics
    ///
    /// Panics if the requested allocation exceeds `isize::MAX` bytes.
    /// Allocation failure follows the standard vector allocation behavior.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Parameters;
    ///
    /// let mut parameters = Parameters::with_capacity(8);
    /// assert!(parameters.is_empty());
    /// parameters.push(42_i32);
    /// assert_eq!(parameters.len(), 1);
    /// ```
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            values: Vec::with_capacity(capacity),
        }
    }

    /// Returns the number of stored parameters, including duplicates and NULLs.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{Parameters, Value};
    ///
    /// let mut parameters = Parameters::new();
    /// parameters.push(42_i32);
    /// parameters.push(Value::null());
    /// assert_eq!(parameters.len(), 2);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns whether the collection contains no parameters.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Parameters;
    ///
    /// let mut parameters = Parameters::new();
    /// assert!(parameters.is_empty());
    /// parameters.push(None::<i32>);
    /// assert!(!parameters.is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Borrows the parameter at the given zero-based index.
    ///
    /// Returns `None` if the index is out of bounds. A stored SQL NULL is
    /// returned as `Some` containing the NULL value, not as `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{Parameters, Value};
    ///
    /// let parameters = Parameters::from(vec![Value::null()]);
    /// assert_eq!(parameters.get(0), Some(&Value::null()));
    /// assert_eq!(parameters.get(1), None);
    /// ```
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Value> {
        self.values.get(index)
    }

    /// Converts and appends a value at the end of the collection.
    ///
    /// Existing parameters retain their order. Owned inputs are transferred
    /// without additional cloning; borrowed inputs follow their [`Value`]
    /// conversion contracts.
    ///
    /// # Panics
    ///
    /// Panics if the resulting allocation exceeds `isize::MAX` bytes or if a
    /// caller-provided conversion panics.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{DataType, Parameters, Value};
    ///
    /// let mut parameters = Parameters::new();
    /// parameters.push(42_i32);
    /// parameters.push(None::<i32>);
    /// assert_eq!(parameters.get(0), Some(&Value::Int32(42)));
    /// assert_eq!(parameters.get(1), Some(&Value::typed_null(DataType::Int32)));
    /// ```
    pub fn push(&mut self, value: impl Into<Value>) {
        self.values.push(value.into());
    }

    /// Removes all parameters while retaining the vector's allocated capacity.
    ///
    /// Owned payloads are dropped. This operation does not guarantee secure
    /// erasure of their memory.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::Parameters;
    ///
    /// let mut parameters = Parameters::with_capacity(4);
    /// parameters.push("Qyra");
    /// parameters.clear();
    /// assert!(parameters.is_empty());
    /// parameters.push(1_i32);
    /// assert_eq!(parameters.len(), 1);
    /// ```
    pub fn clear(&mut self) {
        self.values.clear();
    }

    /// Borrows all parameters as an immutable slice in insertion order.
    ///
    /// No allocation or cloning is performed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{Parameters, Value};
    ///
    /// let parameters: Parameters = [1_i32, 2].into_iter().collect();
    /// assert_eq!(parameters.as_slice(), &[Value::Int32(1), Value::Int32(2)]);
    /// ```
    #[must_use]
    pub fn as_slice(&self) -> &[Value] {
        self.values.as_slice()
    }

    /// Returns an iterator borrowing the parameters in insertion order.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{Parameters, Value};
    ///
    /// let parameters: Parameters = [1_i32, 2].into_iter().collect();
    /// let mut iter = parameters.iter();
    /// assert_eq!(iter.next(), Some(&Value::Int32(1)));
    /// assert_eq!(iter.next(), Some(&Value::Int32(2)));
    /// assert_eq!(iter.next(), None);
    /// ```
    #[must_use = "iterators are lazy and must be consumed"]
    pub fn iter(&self) -> slice::Iter<'_, Value> {
        self.values.iter()
    }

    /// Consumes the collection and returns its underlying owned vector.
    ///
    /// The existing allocation and contained values are transferred without
    /// cloning or reallocating.
    ///
    /// # Examples
    ///
    /// ```
    /// use qyra_core::{Parameters, Value};
    ///
    /// let parameters: Parameters = [1_i32, 2].into_iter().collect();
    /// assert_eq!(parameters.into_vec(), vec![Value::Int32(1), Value::Int32(2)]);
    /// ```
    #[must_use]
    pub fn into_vec(self) -> Vec<Value> {
        self.values
    }
}

impl Debug for Parameters {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Parameters {{ len: {} }}", self.len())
    }
}

impl From<Vec<Value>> for Parameters {
    /// Transfers an owned vector into the collection without cloning its values.
    fn from(values: Vec<Value>) -> Self {
        Self { values }
    }
}

impl From<Parameters> for Vec<Value> {
    /// Transfers the underlying vector out of the collection.
    fn from(parameters: Parameters) -> Self {
        parameters.into_vec()
    }
}

impl<T: Into<Value>> FromIterator<T> for Parameters {
    /// Converts and collects incoming items in iteration order.
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self {
            values: iter.into_iter().map(Into::into).collect(),
        }
    }
}

impl<T: Into<Value>> Extend<T> for Parameters {
    /// Converts and appends incoming items in iteration order.
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.values.extend(iter.into_iter().map(Into::into));
    }
}

impl IntoIterator for Parameters {
    type Item = Value;
    type IntoIter = vec::IntoIter<Value>;

    /// Consumes the collection and yields owned values in insertion order.
    fn into_iter(self) -> Self::IntoIter {
        self.into_vec().into_iter()
    }
}

impl<'a> IntoIterator for &'a Parameters {
    type Item = &'a Value;
    type IntoIter = slice::Iter<'a, Value>;

    /// Borrows the collection and yields references in insertion order.
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use crate::datatype::DataType;
    use crate::parameter::Parameters;
    use crate::value::Value;

    #[test]
    fn constructs_empty_parameters() {
        let parameters = Parameters::new();
        assert!(parameters.is_empty());
        assert_eq!(parameters.len(), 0);
        assert_eq!(parameters.values.capacity(), 0);
    }

    #[test]
    fn constructs_default_parameters() {
        let parameters = Parameters::default();
        assert_eq!(parameters, Parameters::new());
        assert_eq!(parameters.values.capacity(), 0);
    }

    #[test]
    fn constructs_parameters_with_capacity() {
        for capacity in [0, 1, 8, 32] {
            let parameters = Parameters::with_capacity(capacity);
            assert!(parameters.is_empty());
            assert!(parameters.values.capacity() >= capacity);
        }
        assert_eq!(Parameters::with_capacity(0).values.capacity(), 0);
    }

    #[test]
    fn pushes_primitive_values() {
        let mut parameters = Parameters::new();
        parameters.push(true);
        parameters.push(-1_i8);
        parameters.push(-2_i16);
        parameters.push(-3_i32);
        parameters.push(-4_i64);
        parameters.push(1_u8);
        parameters.push(2_u16);
        parameters.push(3_u32);
        parameters.push(4_u64);
        parameters.push(1.25_f32);
        parameters.push(2.5_f64);
        parameters.push(String::from("owned"));
        parameters.push("borrowed");
        parameters.push(vec![1_u8, 2]);
        parameters.push([3_u8, 4].as_slice());

        assert_eq!(
            parameters.as_slice(),
            &[
                Value::Boolean(true),
                Value::Int8(-1),
                Value::Int16(-2),
                Value::Int32(-3),
                Value::Int64(-4),
                Value::UInt8(1),
                Value::UInt16(2),
                Value::UInt32(3),
                Value::UInt64(4),
                Value::Float32(1.25),
                Value::Float64(2.5),
                Value::Text(String::from("owned")),
                Value::Text(String::from("borrowed")),
                Value::Binary(vec![1, 2]),
                Value::Binary(vec![3, 4]),
            ],
        );

        parameters.clear();
        parameters.push(Some(false));
        parameters.push(Some(-1_i8));
        parameters.push(Some(-2_i16));
        parameters.push(Some(-3_i32));
        parameters.push(Some(-4_i64));
        parameters.push(Some(1_u8));
        parameters.push(Some(2_u16));
        parameters.push(Some(3_u32));
        parameters.push(Some(4_u64));
        parameters.push(Some(1.25_f32));
        parameters.push(Some(2.5_f64));
        parameters.push(Some(String::from("optional")));
        parameters.push(Some(vec![5_u8, 6]));

        assert_eq!(
            parameters.as_slice(),
            &[
                Value::Boolean(false),
                Value::Int8(-1),
                Value::Int16(-2),
                Value::Int32(-3),
                Value::Int64(-4),
                Value::UInt8(1),
                Value::UInt16(2),
                Value::UInt32(3),
                Value::UInt64(4),
                Value::Float32(1.25),
                Value::Float64(2.5),
                Value::Text(String::from("optional")),
                Value::Binary(vec![5, 6]),
            ],
        );
    }

    #[test]
    fn pushes_existing_values() {
        let mut parameters = Parameters::new();
        let values = String::from("existing");
        let pointer = values.as_ptr();
        let value = Value::Text(values);
        parameters.push(value);
        assert_eq!(parameters.get(0), Some(&Value::from("existing")));
        assert_eq!(
            parameters.get(0).and_then(Value::as_str).map(str::as_ptr),
            Some(pointer),
        );
    }

    #[test]
    fn preserves_parameter_order_and_duplicates() {
        let mut parameters = Parameters::new();
        parameters.push(2_i32);
        parameters.push("Qyra");
        parameters.push(2_i32);
        parameters.push(1_i32);
        assert_eq!(
            parameters.as_slice(),
            &[
                Value::Int32(2),
                Value::from("Qyra"),
                Value::Int32(2),
                Value::Int32(1),
            ],
        );
    }

    #[test]
    fn preserves_typed_and_untyped_null_values() {
        let mut parameters = Parameters::new();
        parameters.push(None::<bool>);
        parameters.push(None::<i8>);
        parameters.push(None::<i16>);
        parameters.push(None::<i32>);
        parameters.push(None::<i64>);
        parameters.push(None::<u8>);
        parameters.push(None::<u16>);
        parameters.push(None::<u32>);
        parameters.push(None::<u64>);
        parameters.push(None::<f32>);
        parameters.push(None::<f64>);
        parameters.push(None::<String>);
        parameters.push(None::<Vec<u8>>);
        parameters.push(Value::null());
        parameters.push(Value::typed_null(DataType::Text));

        assert_eq!(
            parameters.as_slice(),
            &[
                Value::typed_null(DataType::Boolean),
                Value::typed_null(DataType::Int8),
                Value::typed_null(DataType::Int16),
                Value::typed_null(DataType::Int32),
                Value::typed_null(DataType::Int64),
                Value::typed_null(DataType::UInt8),
                Value::typed_null(DataType::UInt16),
                Value::typed_null(DataType::UInt32),
                Value::typed_null(DataType::UInt64),
                Value::typed_null(DataType::Float32),
                Value::typed_null(DataType::Float64),
                Value::typed_null(DataType::Text),
                Value::typed_null(DataType::Binary),
                Value::null(),
                Value::typed_null(DataType::Text),
            ],
        );
    }

    #[test]
    fn returns_parameter_count() {
        let mut parameters = Parameters::new();
        assert_eq!(parameters.len(), 0);
        parameters.push(1_i32);
        assert_eq!(parameters.len(), 1);
        parameters.push(1_i32);
        parameters.push(Value::null());
        assert_eq!(parameters.len(), 3);
    }

    #[test]
    fn identifies_empty_parameters() {
        let mut parameters = Parameters::new();
        assert!(parameters.is_empty());
        parameters.push(Value::null());
        assert!(!parameters.is_empty());
        parameters.clear();
        assert!(parameters.is_empty());
    }

    #[test]
    fn gets_parameters_by_index() {
        let parameters = Parameters::from(vec![
            Value::Int32(1),
            Value::null(),
            Value::typed_null(DataType::Text),
        ]);
        assert_eq!(parameters.get(0), Some(&Value::Int32(1)));
        assert_eq!(parameters.get(1), Some(&Value::null()));
        assert_eq!(parameters.get(2), Some(&Value::typed_null(DataType::Text)),);
    }

    #[test]
    fn returns_none_for_invalid_parameter_indices() {
        let parameters = Parameters::new();
        assert_eq!(parameters.get(0), None);
        assert_eq!(parameters.get(usize::MAX), None);
        let parameters = Parameters::from(vec![Value::null()]);
        for index in [1, 2, usize::MAX] {
            assert_eq!(parameters.get(index), None);
        }
    }

    #[test]
    fn borrows_parameters_as_slice() {
        let parameters = Parameters::from(vec![Value::Int32(1), Value::Int32(2)]);
        let values = parameters.as_slice();
        assert_eq!(values, &[Value::Int32(1), Value::Int32(2)]);
        assert_eq!(values.as_ptr(), parameters.values.as_ptr());
        assert_eq!(Parameters::new().as_slice(), []);
    }

    #[test]
    fn iterates_over_borrowed_parameters() {
        let parameters = Parameters::from(vec![Value::Int32(1), Value::Int32(2)]);
        let mut iter = parameters.iter();
        assert_eq!(iter.len(), 2);
        assert_eq!(iter.next(), Some(&Value::Int32(1)));
        assert_eq!(iter.next(), Some(&Value::Int32(2)));
        assert_eq!(iter.next(), None);
        assert_eq!(parameters.len(), 2);
        assert_eq!(Parameters::new().iter().next(), None);
    }

    #[test]
    fn clears_parameters_and_retains_capacity() {
        let mut parameters = Parameters::with_capacity(8);
        parameters.push("Qyra");
        parameters.push(vec![1_u8, 2]);
        parameters.push(Value::null());
        let capacity = parameters.values.capacity();
        let pointer = parameters.values.as_ptr();
        parameters.clear();
        assert!(parameters.is_empty());
        assert_eq!(parameters.values.capacity(), capacity);
        assert_eq!(parameters.values.as_ptr(), pointer);
        parameters.push(42_i32);
        assert_eq!(parameters.get(0), Some(&Value::Int32(42)));
        assert_eq!(parameters.values.as_ptr(), pointer);
    }

    #[test]
    fn constructs_parameters_from_owned_vector() {
        let values = vec![Value::Int32(1), Value::null(), Value::Int32(1)];
        let expected = values.clone();
        let parameters = Parameters::from(values);
        assert_eq!(parameters.as_slice(), expected.as_slice());
        assert!(Parameters::from(Vec::<Value>::new()).is_empty());
    }

    #[test]
    fn converts_parameters_into_owned_vector() {
        let expected = vec![Value::from("Qyra"), Value::null()];
        let parameters = Parameters::from(expected.clone());
        assert_eq!(parameters.clone().into_vec(), expected);
        assert_eq!(Vec::<Value>::from(parameters), expected);
        assert_eq!(Parameters::new().into_vec(), [] as [Value; 0]);
    }

    #[test]
    fn preserves_vector_allocation_during_conversions() {
        let mut values = Vec::with_capacity(8);
        values.push(Value::from("Qyra"));
        values.push(Value::null());
        let pointer = values.as_ptr();
        let capacity = values.capacity();
        let parameters = Parameters::from(values);
        assert_eq!(parameters.as_slice().as_ptr(), pointer);
        assert_eq!(parameters.values.capacity(), capacity);
        let values = parameters.into_vec();
        assert_eq!(values.as_ptr(), pointer);
        assert_eq!(values.capacity(), capacity);
        let parameters = Parameters::from(values);
        let values: Vec<Value> = parameters.into();
        assert_eq!(values.as_ptr(), pointer);
        assert_eq!(values.capacity(), capacity);
        assert_eq!(values, vec![Value::from("Qyra"), Value::null()]);
    }

    #[test]
    fn collects_values_from_iterator() {
        let parameters: Parameters = [2_i32, 1, 2].into_iter().collect();
        assert_eq!(
            parameters.as_slice(),
            &[Value::Int32(2), Value::Int32(1), Value::Int32(2)],
        );
        let parameters: Parameters = ["one", "two"].into_iter().collect();
        assert_eq!(
            parameters.as_slice(),
            &[Value::from("one"), Value::from("two")],
        );
        let values = String::from("owned");
        let pointer = values.as_ptr();
        let parameters: Parameters = [values].into_iter().collect();
        assert_eq!(
            parameters.get(0).and_then(Value::as_str).map(str::as_ptr),
            Some(pointer),
        );
        let parameters: Parameters = [Some(7_i32), None].into_iter().collect();
        assert_eq!(
            parameters.as_slice(),
            &[Value::Int32(7), Value::typed_null(DataType::Int32)],
        );
        let parameters: Parameters = [Value::null(), Value::Int32(3)].into_iter().collect();
        assert_eq!(parameters.as_slice(), &[Value::null(), Value::Int32(3)]);
        let parameters: Parameters = std::iter::empty::<Value>().collect();
        assert!(parameters.is_empty());
    }

    #[test]
    fn extends_parameters_from_iterator() {
        let mut parameters = Parameters::new();
        parameters.push(1_i32);
        parameters.extend([2_i32, 2]);
        parameters.extend(["borrowed"]);
        let values = String::from("owned");
        let pointer = values.as_ptr();
        parameters.extend([values]);
        parameters.extend([Some(3_i32), None]);
        parameters.extend([Value::null(), Value::Boolean(false)]);
        parameters.extend(std::iter::empty::<Value>());
        assert_eq!(
            parameters.as_slice(),
            &[
                Value::Int32(1),
                Value::Int32(2),
                Value::Int32(2),
                Value::from("borrowed"),
                Value::from("owned"),
                Value::Int32(3),
                Value::typed_null(DataType::Int32),
                Value::null(),
                Value::Boolean(false),
            ],
        );
        assert_eq!(
            parameters.get(4).and_then(Value::as_str).map(str::as_ptr),
            Some(pointer),
        );
    }

    #[test]
    fn consumes_parameters_through_owned_iteration() {
        let values = String::from("Qyra");
        let pointer = values.as_ptr();
        let value = vec![1_u8, 2];
        let capacity = value.capacity();
        let original = value.as_ptr();
        let parameters = Parameters::from(vec![
            Value::Text(values),
            Value::Binary(value),
            Value::null(),
        ]);
        let mut iter = parameters.into_iter();
        let Some(Value::Text(value)) = iter.next() else {
            panic!("expected owned text");
        };
        assert_eq!(value, "Qyra");
        assert_eq!(value.as_ptr(), pointer);
        let Some(Value::Binary(value)) = iter.next() else {
            panic!("expected owned binary");
        };
        assert_eq!(value, vec![1, 2]);
        assert_eq!(value.as_ptr(), original);
        assert_eq!(value.capacity(), capacity);
        assert_eq!(iter.next(), Some(Value::null()));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn supports_borrowed_into_iterator() {
        let parameters = Parameters::from(vec![Value::Int32(1), Value::null()]);
        let values: Vec<&Value> = IntoIterator::into_iter(&parameters).collect();
        assert_eq!(values, vec![&Value::Int32(1), &Value::null()]);
        assert_eq!(parameters.len(), 2);
        assert!(
            values
                .iter()
                .zip(parameters.as_slice())
                .all(|(left, right)| std::ptr::eq(*left, right))
        );
    }

    #[test]
    fn compares_parameters_structurally() {
        let mut left = Parameters::with_capacity(8);
        let mut right = Parameters::with_capacity(32);
        left.extend([Value::Int32(1), Value::typed_null(DataType::Text)]);
        right.extend([Value::Int32(1), Value::typed_null(DataType::Text)]);
        assert_eq!(left, right);
        right.push(Value::null());
        assert_ne!(left, right);
        assert_ne!(
            Parameters::from(vec![Value::Int32(1)]),
            Parameters::from(vec![Value::Int64(1)]),
        );
        assert_ne!(
            Parameters::from(vec![Value::typed_null(DataType::Int32)]),
            Parameters::from(vec![Value::typed_null(DataType::Text)]),
        );
        assert_ne!(
            Parameters::from(vec![Value::typed_null(DataType::Text)]),
            Parameters::from(vec![Value::null()]),
        );
        assert_eq!(
            Parameters::from(vec![Value::null()]),
            Parameters::from(vec![Value::null()]),
        );
        assert_eq!(
            Parameters::from(vec![Value::Float32(f32::INFINITY)]),
            Parameters::from(vec![Value::Float32(f32::INFINITY)]),
        );
        assert_ne!(
            Parameters::from(vec![Value::Float64(f64::INFINITY)]),
            Parameters::from(vec![Value::Float64(f64::NEG_INFINITY)]),
        );
        assert_eq!(Parameters::new(), Parameters::with_capacity(8));
    }

    #[test]
    fn compares_parameters_in_insertion_order() {
        let left: Parameters = [1_i32, 2].into_iter().collect();
        let right: Parameters = [2_i32, 1].into_iter().collect();
        assert_ne!(left, right);
        let right: Parameters = [1_i32, 2].into_iter().collect();
        assert_eq!(left, right);
    }

    #[test]
    fn preserves_nan_equality_semantics() {
        for value in [Value::Float32(f32::NAN), Value::Float64(f64::NAN)] {
            let parameters = Parameters::from(vec![value]);
            assert!(!PartialEq::eq(&parameters, &parameters));
            assert_ne!(parameters, parameters.clone());
        }
    }

    #[test]
    fn preserves_signed_zero_equality_semantics() {
        let left = Parameters::from(vec![Value::Float32(0.0), Value::Float64(0.0)]);
        let right = Parameters::from(vec![Value::Float32(-0.0), Value::Float64(-0.0)]);
        assert_eq!(left, right);
    }

    #[test]
    fn clones_parameters_independently() {
        let parameters = Parameters::from(vec![Value::from("Qyra"), Value::from(vec![1_u8, 2])]);
        let mut cloned = parameters.clone();
        assert_eq!(parameters, cloned);
        assert_ne!(parameters.as_slice().as_ptr(), cloned.as_slice().as_ptr());
        let Some(Value::Text(left)) = parameters.get(0) else {
            panic!("expected original text");
        };
        let Some(Value::Text(right)) = cloned.get(0) else {
            panic!("expected cloned text");
        };
        assert_ne!(left.as_ptr(), right.as_ptr());
        let Some(Value::Binary(left)) = parameters.get(1) else {
            panic!("expected original binary");
        };
        let Some(Value::Binary(right)) = cloned.get(1) else {
            panic!("expected cloned binary");
        };
        assert_ne!(left.as_ptr(), right.as_ptr());
        cloned.clear();
        cloned.push(false);
        assert_eq!(parameters.len(), 2);
        assert_eq!(parameters.get(0), Some(&Value::from("Qyra")));
        assert_eq!(parameters.get(1), Some(&Value::from(vec![1_u8, 2])));
        assert_eq!(cloned.as_slice(), &[Value::Boolean(false)]);
    }

    #[test]
    fn displays_empty_parameters_debug_count() {
        assert_eq!(format!("{:?}", Parameters::new()), "Parameters { len: 0 }");
        assert_eq!(
            format!("{:?}", Parameters::with_capacity(64)),
            "Parameters { len: 0 }",
        );
    }

    #[test]
    fn displays_non_empty_parameters_debug_count() {
        let parameters = Parameters::from(vec![
            Value::Boolean(true),
            Value::Int8(-7),
            Value::Int16(-123),
            Value::Int32(-12345),
            Value::Int64(-123_456_789),
            Value::UInt8(97),
            Value::UInt16(1234),
            Value::UInt32(12345),
            Value::UInt64(123_456_789),
            Value::Float32(1.25),
            Value::Float64(2.5),
            Value::from("SYNTHETIC-SECRET"),
            Value::Binary(vec![91, 92, 93]),
            Value::typed_null(DataType::Text),
            Value::null(),
        ]);
        assert_eq!(format!("{parameters:?}"), "Parameters { len: 15 }");
        assert_eq!(format!("{parameters:#?}"), "Parameters { len: 15 }");
        let parameters = Parameters::from(vec![Value::from("synthetic-secret")]);
        assert_eq!(format!("{parameters:?}"), "Parameters { len: 1 }");
    }

    #[test]
    fn redacts_parameters_under_alternate_debug() {
        let mut parameters = Parameters::with_capacity(64);
        parameters.push("SYNTHETIC-SECRET");
        parameters.push(vec![91_u8, 92, 93]);
        parameters.push(Value::typed_null(DataType::Binary));
        assert_eq!(format!("{parameters:#?}"), "Parameters { len: 3 }");
        assert_eq!(format!("{parameters:?}"), format!("{parameters:#?}"));
        assert_eq!(format!("{:#?}", Parameters::new()), "Parameters { len: 0 }");
    }

    #[test]
    fn redacts_parameters_inside_debug_collections() {
        let values = [
            Parameters::from(vec![Value::from("SYNTHETIC-SECRET"), Value::null()]),
            Parameters::new(),
        ];
        assert_eq!(
            format!("{values:?}"),
            "[Parameters { len: 2 }, Parameters { len: 0 }]",
        );
        assert_eq!(
            format!("{values:#?}"),
            "[\n    Parameters { len: 2 },\n    Parameters { len: 0 },\n]",
        );
    }
}
