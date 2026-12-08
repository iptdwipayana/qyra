//! Integration verification for the Qyra Core foundation.
//!
//! This integration suite verifies interoperability between dialect
//! identification, logical database types, database values, ordered bind
//! parameters, and compiled statements through their intentional public APIs.
//!
//! The tests validate cross-capability behavior, ownership preservation, error
//! contracts, and sensitive diagnostic protection without requiring database
//! connections or external dependencies.

use std::error::Error;

use qyra_core::CompiledStatement;
use qyra_core::CompiledStatementError;
use qyra_core::DataType;
use qyra_core::Dialect;
use qyra_core::Parameters;
use qyra_core::ParseDialectError;
use qyra_core::Value;
use qyra_core::ValueConversionError;

fn assert_error_traits<T: Error + Send + Sync + 'static>(_: &T) {}

#[test]
fn exposes_all_foundational_types_at_crate_root() -> Result<(), Box<dyn Error>> {
    let dialect: Dialect = "postgres".parse()?;
    let data_type: DataType = DataType::Int32;
    let value: Value = Value::from(42_i32);
    assert_eq!(value.data_type(), Some(data_type));
    let parameters: Parameters = [value].into_iter().collect();
    let statement: CompiledStatement = CompiledStatement::new(dialect, "SELECT $1", parameters)?;
    assert_eq!(statement.parameter_count(), 1);

    let error: ParseDialectError = "unsupported".parse::<Dialect>().unwrap_err();
    assert_eq!(error.to_string(), "unsupported SQL dialect");
    let error: ValueConversionError = i64::try_from(Value::Int32(42)).unwrap_err();
    assert!(matches!(error, ValueConversionError::TypeMismatch { .. }));
    let error: CompiledStatementError =
        CompiledStatement::new(dialect, "", Parameters::new()).unwrap_err();
    assert_eq!(error, CompiledStatementError::EmptySql);
    Ok(())
}

#[test]
fn exposes_identical_types_through_owning_modules() -> Result<(), Box<dyn Error>> {
    let data_type: qyra_core::datatype::DataType = DataType::Text;
    let dialect: qyra_core::dialect::Dialect = Dialect::Sqlite;
    let value: qyra_core::value::Value = Value::typed_null(data_type);
    let parameters: qyra_core::parameter::Parameters = Parameters::from(vec![value]);
    let statement: qyra_core::statement::CompiledStatement =
        CompiledStatement::new(dialect, "SELECT ?", parameters)?;
    let actual: CompiledStatement = statement;
    assert_eq!(
        actual.parameters().get(0),
        Some(&Value::typed_null(DataType::Text))
    );

    let error: qyra_core::dialect::ParseDialectError =
        "unsupported".parse::<Dialect>().unwrap_err();
    let actual: ParseDialectError = error;
    assert_eq!(actual.to_string(), "unsupported SQL dialect");
    let error: qyra_core::value::ValueConversionError =
        String::try_from(Value::null()).unwrap_err();
    let actual: ValueConversionError = error;
    assert!(matches!(
        actual,
        ValueConversionError::UnexpectedNull { .. }
    ));
    let error: qyra_core::statement::CompiledStatementError = CompiledStatementError::EmptySql;
    let actual: CompiledStatementError = error;
    assert_eq!(actual, CompiledStatementError::EmptySql);
    Ok(())
}

#[test]
fn constructs_statements_from_parsed_dialects() -> Result<(), Box<dyn Error>> {
    let cases = [
        ("postgres", Dialect::Postgres, "SELECT $1, $2"),
        ("sqlite", Dialect::Sqlite, "SELECT ?, ?"),
        ("mysql", Dialect::MySql, "SELECT ?, ?"),
    ];
    for (input, expected, sql) in cases {
        let dialect: Dialect = input.parse()?;
        assert_eq!(dialect, expected);
        assert_eq!(dialect.as_str(), input);
        let parameters: Parameters = [42_i32, 7].into_iter().collect();
        let statement = CompiledStatement::new(dialect, sql, parameters)?;
        assert_eq!(statement.dialect(), expected);
        assert_eq!(statement.sql(), sql);
        assert_eq!(statement.parameter_count(), 2);
        let (dialect, original, parameters) = statement.into_parts();
        assert_eq!(dialect, expected);
        assert_eq!(dialect.as_str(), input);
        assert_eq!(original, sql);
        assert_eq!(parameters.as_slice(), &[Value::Int32(42), Value::Int32(7)]);
    }
    Ok(())
}

#[test]
fn preserves_explicit_dialects_and_original_sql() -> Result<(), Box<dyn Error>> {
    let sql = "  SELECT '你好', $1;\n";
    for dialect in [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql] {
        let statement = CompiledStatement::new(dialect, sql, vec![Value::Int32(42)])?;
        assert_eq!(statement.dialect(), dialect);
        assert_eq!(statement.sql(), sql);
        let (actual, original, parameters) = statement.into_parts();
        assert_eq!(actual, dialect);
        assert_eq!(original, sql);
        assert_eq!(parameters.as_slice(), &[Value::Int32(42)]);
    }
    Ok(())
}

#[test]
fn keeps_sql_validation_independent_of_placeholder_syntax() -> Result<(), Box<dyn Error>> {
    for dialect in [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql] {
        for sql in ["SELECT $1", "SELECT ?", "INVALID SQL", "-- comment only"] {
            let statement = CompiledStatement::new(dialect, sql, Parameters::new())?;
            assert_eq!(statement.sql(), sql);
            assert!(!statement.has_parameters());
        }
        let statement = CompiledStatement::new(dialect, "SELECT 1", vec![Value::Int32(42)])?;
        assert_eq!(statement.parameter_count(), 1);
        for sql in ["", " \t\n", "\u{2003}"] {
            assert_eq!(
                CompiledStatement::new(dialect, sql, Parameters::new()),
                Err(CompiledStatementError::EmptySql),
            );
        }
        for sql in ["\0SELECT 1", "SELECT\0 1", "SELECT 1\0"] {
            assert_eq!(
                CompiledStatement::new(dialect, sql, Parameters::new()),
                Err(CompiledStatementError::ContainsNul),
            );
        }
    }
    Ok(())
}

#[test]
fn preserves_primitive_values_across_foundational_representations() -> Result<(), Box<dyn Error>> {
    let mut parameters = Parameters::new();
    parameters.push(true);
    parameters.push(-8_i8);
    parameters.push(-16_i16);
    parameters.push(-32_i32);
    parameters.push(-64_i64);
    parameters.push(8_u8);
    parameters.push(16_u16);
    parameters.push(32_u32);
    parameters.push(64_u64);
    parameters.push(1.25_f32);
    parameters.push(2.5_f64);
    parameters.push(String::from("Qyra"));
    parameters.push(vec![1_u8, 2, 3]);
    parameters.push("Qyra borrowed");
    parameters.push(&[4_u8, 5, 6][..]);
    let cases = [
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
        (Value::Float64(2.5_f64), DataType::Float64),
        (Value::Text(String::from("Qyra")), DataType::Text),
        (Value::Binary(vec![1_u8, 2, 3]), DataType::Binary),
        (Value::Text(String::from("Qyra borrowed")), DataType::Text),
        (Value::Binary(vec![4_u8, 5, 6]), DataType::Binary),
    ];
    let statement = CompiledStatement::new(Dialect::Postgres, "SELECT 1", parameters)?;
    assert_eq!(statement.parameter_count(), cases.len());
    for (value, (expected, data_type)) in statement.parameters().iter().zip(&cases) {
        assert_eq!(value, expected);
        assert_eq!(value.data_type(), Some(*data_type));
        assert!(!value.is_null());
    }
    let (_, _, parameters) = statement.into_parts();
    let expected: Vec<Value> = cases.into_iter().map(|(value, _)| value).collect();
    assert_eq!(parameters.into_vec(), expected);
    Ok(())
}

#[test]
fn preserves_optional_values_across_foundational_representations() -> Result<(), Box<dyn Error>> {
    let mut parameters = Parameters::new();
    parameters.push(Some(true));
    parameters.push(None::<bool>);
    parameters.push(Some(-8_i8));
    parameters.push(None::<i8>);
    parameters.push(Some(-16_i16));
    parameters.push(None::<i16>);
    parameters.push(Some(-32_i32));
    parameters.push(None::<i32>);
    parameters.push(Some(-64_i64));
    parameters.push(None::<i64>);
    parameters.push(Some(8_u8));
    parameters.push(None::<u8>);
    parameters.push(Some(16_u16));
    parameters.push(None::<u16>);
    parameters.push(Some(32_u32));
    parameters.push(None::<u32>);
    parameters.push(Some(64_u64));
    parameters.push(None::<u64>);
    parameters.push(Some(1.25_f32));
    parameters.push(None::<f32>);
    parameters.push(Some(2.5_f64));
    parameters.push(None::<f64>);
    parameters.push(Some(String::from("Qyra")));
    parameters.push(None::<String>);
    parameters.push(Some(vec![1_u8, 2, 3]));
    parameters.push(None::<Vec<u8>>);
    let expected = [
        Value::Boolean(true),
        Value::typed_null(DataType::Boolean),
        Value::Int8(-8_i8),
        Value::typed_null(DataType::Int8),
        Value::Int16(-16_i16),
        Value::typed_null(DataType::Int16),
        Value::Int32(-32_i32),
        Value::typed_null(DataType::Int32),
        Value::Int64(-64_i64),
        Value::typed_null(DataType::Int64),
        Value::UInt8(8_u8),
        Value::typed_null(DataType::UInt8),
        Value::UInt16(16_u16),
        Value::typed_null(DataType::UInt16),
        Value::UInt32(32_u32),
        Value::typed_null(DataType::UInt32),
        Value::UInt64(64_u64),
        Value::typed_null(DataType::UInt64),
        Value::Float32(1.25_f32),
        Value::typed_null(DataType::Float32),
        Value::Float64(2.5_f64),
        Value::typed_null(DataType::Float64),
        Value::Text(String::from("Qyra")),
        Value::typed_null(DataType::Text),
        Value::Binary(vec![1_u8, 2, 3]),
        Value::typed_null(DataType::Binary),
    ];
    let statement = CompiledStatement::new(Dialect::Sqlite, "SELECT 1", parameters)?;
    assert_eq!(statement.parameter_count(), expected.len());
    assert_eq!(statement.parameters().as_slice(), &expected);
    let (_, _, parameters) = statement.into_parts();
    assert_eq!(parameters.as_slice(), &expected);
    for (index, value) in parameters.iter().enumerate() {
        assert_eq!(value.is_typed_null(), index % 2 == 1);
        assert_eq!(value.data_type(), expected[index].data_type());
    }
    Ok(())
}

#[test]
fn preserves_typed_nulls_through_compiled_statements() -> Result<(), Box<dyn Error>> {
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
    let parameters: Parameters = cases
        .iter()
        .map(|(data_type, _)| Value::typed_null(*data_type))
        .collect();
    let statement = CompiledStatement::new(Dialect::MySql, "SELECT 1", parameters)?;
    assert_eq!(statement.parameter_count(), cases.len());
    for (value, (data_type, expected)) in statement.parameters().iter().zip(cases) {
        assert_eq!(data_type.as_str(), expected);
        assert_eq!(value.data_type(), Some(data_type));
        assert!(value.is_null());
        assert!(value.is_typed_null());
        assert!(!value.is_untyped_null());
        assert_eq!(value, &Value::typed_null(data_type));
    }
    let (_, _, parameters) = statement.into_parts();
    for (value, (data_type, _)) in parameters.into_iter().zip(cases) {
        assert_eq!(value, Value::typed_null(data_type));
    }
    Ok(())
}

#[test]
fn distinguishes_untyped_null_from_absent_parameters() -> Result<(), Box<dyn Error>> {
    let statement = CompiledStatement::new(Dialect::Postgres, "SELECT $1", vec![Value::null()])?;
    assert!(statement.has_parameters());
    assert_eq!(statement.parameter_count(), 1);
    assert_eq!(statement.parameters().get(0), Some(&Value::null()));
    assert_eq!(statement.parameters().get(1), None);
    let (_, _, parameters) = statement.into_parts();
    let value = parameters.get(0).expect("stored SQL NULL");
    assert!(value.is_null());
    assert!(value.is_untyped_null());
    assert!(!value.is_typed_null());
    assert_eq!(value.data_type(), None);
    assert_eq!(parameters.get(usize::MAX), None);
    Ok(())
}

#[test]
fn preserves_strict_value_extraction_after_statement_consumption() -> Result<(), Box<dyn Error>> {
    let values = vec![
        Value::from(true),
        Value::from(-8_i8),
        Value::from(-16_i16),
        Value::from(-32_i32),
        Value::from(-64_i64),
        Value::from(8_u8),
        Value::from(16_u16),
        Value::from(32_u32),
        Value::from(64_u64),
        Value::from(1.25_f32),
        Value::from(2.5_f64),
        Value::from(String::from("Qyra")),
        Value::from(vec![1_u8, 2, 3]),
        Value::Int32(42),
        Value::typed_null(DataType::Text),
        Value::null(),
    ];
    let statement = CompiledStatement::new(Dialect::Postgres, "SELECT 1", values)?;
    let (_, _, parameters) = statement.into_parts();
    let mut iter = parameters.into_iter();
    assert!(bool::try_from(iter.next().expect("Boolean parameter"))?);
    assert_eq!(i8::try_from(iter.next().expect("Int8 parameter"))?, -8_i8);
    assert_eq!(
        i16::try_from(iter.next().expect("Int16 parameter"))?,
        -16_i16
    );
    assert_eq!(
        i32::try_from(iter.next().expect("Int32 parameter"))?,
        -32_i32
    );
    assert_eq!(
        i64::try_from(iter.next().expect("Int64 parameter"))?,
        -64_i64
    );
    assert_eq!(u8::try_from(iter.next().expect("UInt8 parameter"))?, 8_u8);
    assert_eq!(
        u16::try_from(iter.next().expect("UInt16 parameter"))?,
        16_u16
    );
    assert_eq!(
        u32::try_from(iter.next().expect("UInt32 parameter"))?,
        32_u32
    );
    assert_eq!(
        u64::try_from(iter.next().expect("UInt64 parameter"))?,
        64_u64
    );
    assert_eq!(
        f32::try_from(iter.next().expect("Float32 parameter"))?.to_bits(),
        1.25_f32.to_bits(),
    );
    assert_eq!(
        f64::try_from(iter.next().expect("Float64 parameter"))?.to_bits(),
        2.5_f64.to_bits(),
    );
    assert_eq!(
        String::try_from(iter.next().expect("Text parameter"))?,
        "Qyra"
    );
    assert_eq!(
        Vec::<u8>::try_from(iter.next().expect("Binary parameter"))?,
        vec![1_u8, 2, 3]
    );
    assert_eq!(
        i64::try_from(iter.next().expect("mismatched parameter")),
        Err(ValueConversionError::TypeMismatch {
            expected: DataType::Int64,
            actual: DataType::Int32,
        }),
    );
    assert_eq!(
        String::try_from(iter.next().expect("typed NULL")),
        Err(ValueConversionError::UnexpectedNull {
            expected: DataType::Text,
            null_type: Some(DataType::Text),
        }),
    );
    assert_eq!(
        bool::try_from(iter.next().expect("untyped NULL")),
        Err(ValueConversionError::UnexpectedNull {
            expected: DataType::Boolean,
            null_type: None
        }),
    );
    assert_eq!(iter.next(), None);
    Ok(())
}

#[test]
fn preserves_parameter_order_through_statement_ownership_transfer() -> Result<(), Box<dyn Error>> {
    let mut parameters: Parameters = [42_i32, 7, 42].into_iter().collect();
    parameters.extend([Some(9_i32), None]);
    parameters.push(Value::null());
    parameters.extend(["Qyra", "Qyra"]);
    let expected = [
        Value::Int32(42),
        Value::Int32(7),
        Value::Int32(42),
        Value::Int32(9),
        Value::typed_null(DataType::Int32),
        Value::null(),
        Value::from("Qyra"),
        Value::from("Qyra"),
    ];
    let statement = CompiledStatement::new(Dialect::Postgres, "SELECT 1", parameters)?;
    assert_eq!(statement.parameters().as_slice(), &expected);
    assert!(IntoIterator::into_iter(statement.parameters()).eq(expected.iter()));
    let (_, _, parameters) = statement.into_parts();
    assert_eq!(parameters.len(), expected.len());
    assert!(parameters.into_iter().eq(expected));
    Ok(())
}

#[test]
fn preserves_owned_allocations_across_foundational_representations() -> Result<(), Box<dyn Error>> {
    let mut sql = String::with_capacity(80);
    sql.push_str("SELECT $1, $2");
    let sql_pointer = sql.as_ptr();
    let sql_capacity = sql.capacity();
    let mut text = String::with_capacity(40);
    text.push_str("Qyra");
    let text_pointer = text.as_ptr();
    let text_capacity = text.capacity();
    let mut bytes = Vec::with_capacity(32);
    bytes.extend([1_u8, 2, 3]);
    let binary_pointer = bytes.as_ptr();
    let binary_capacity = bytes.capacity();
    let mut values = Vec::with_capacity(12);
    values.push(Value::from(text));
    values.push(Value::from(bytes));
    let parameters_pointer = values.as_ptr();
    let parameters_capacity = values.capacity();
    let parameters = Parameters::from(values);
    assert_eq!(parameters.as_slice().as_ptr(), parameters_pointer);
    let statement = CompiledStatement::new(Dialect::Postgres, sql, parameters)?;
    assert_eq!(statement.sql().as_ptr(), sql_pointer);
    assert_eq!(
        statement.parameters().as_slice().as_ptr(),
        parameters_pointer
    );
    assert_eq!(
        statement
            .parameters()
            .get(0)
            .and_then(Value::as_str)
            .map(str::as_ptr),
        Some(text_pointer),
    );
    assert_eq!(
        statement
            .parameters()
            .get(1)
            .and_then(Value::as_bytes)
            .map(<[u8]>::as_ptr),
        Some(binary_pointer),
    );
    let (_, sql, parameters) = statement.into_parts();
    assert_eq!(sql.as_ptr(), sql_pointer);
    assert_eq!(sql.capacity(), sql_capacity);
    let values = parameters.into_vec();
    assert_eq!(values.as_ptr(), parameters_pointer);
    assert_eq!(values.capacity(), parameters_capacity);
    let mut iter = values.into_iter();
    let text = String::try_from(iter.next().expect("text parameter"))?;
    let bytes = Vec::<u8>::try_from(iter.next().expect("binary parameter"))?;
    assert_eq!(text.as_ptr(), text_pointer);
    assert_eq!(text.capacity(), text_capacity);
    assert_eq!(bytes.as_ptr(), binary_pointer);
    assert_eq!(bytes.capacity(), binary_capacity);
    assert_eq!(text, "Qyra");
    assert_eq!(bytes, vec![1, 2, 3]);
    assert_eq!(iter.next(), None);
    Ok(())
}

#[test]
fn reconstructs_statements_without_losing_foundational_information() -> Result<(), Box<dyn Error>> {
    for dialect in [Dialect::Postgres, Dialect::Sqlite, Dialect::MySql] {
        let values = vec![
            Value::from("Qyra"),
            Value::Int32(42),
            Value::typed_null(DataType::Binary),
            Value::null(),
            Value::Int32(42),
        ];
        let sql = " SELECT 1;\n";
        let original = CompiledStatement::new(dialect, sql, values.clone())?;
        let statement = CompiledStatement::new(dialect, sql, values)?;
        let (dialect, sql, parameters) = statement.into_parts();
        let reconstructed = CompiledStatement::new(dialect, sql, parameters)?;
        assert_eq!(reconstructed, original);
    }
    Ok(())
}

#[test]
fn clones_foundational_representations_independently() -> Result<(), Box<dyn Error>> {
    let original = CompiledStatement::new(
        Dialect::Sqlite,
        "SELECT ?, ?",
        vec![Value::from("Qyra"), Value::from(vec![1_u8, 2, 3])],
    )?;
    let cloned = original.clone();
    assert_eq!(cloned, original);
    assert_ne!(cloned.sql().as_ptr(), original.sql().as_ptr());
    assert_ne!(
        cloned.parameters().as_slice().as_ptr(),
        original.parameters().as_slice().as_ptr()
    );
    assert_ne!(
        cloned
            .parameters()
            .get(0)
            .and_then(Value::as_str)
            .map(str::as_ptr),
        original
            .parameters()
            .get(0)
            .and_then(Value::as_str)
            .map(str::as_ptr),
    );
    assert_ne!(
        cloned
            .parameters()
            .get(1)
            .and_then(Value::as_bytes)
            .map(<[u8]>::as_ptr),
        original
            .parameters()
            .get(1)
            .and_then(Value::as_bytes)
            .map(<[u8]>::as_ptr),
    );
    let (dialect, mut sql, parameters) = cloned.into_parts();
    sql.push_str("; -- changed");
    let mut iter = parameters.into_iter();
    let mut text = String::try_from(iter.next().expect("text parameter"))?;
    let mut bytes = Vec::<u8>::try_from(iter.next().expect("binary parameter"))?;
    text.push_str(" changed");
    bytes.push(4);
    let reconstructed =
        CompiledStatement::new(dialect, sql, vec![Value::from(text), Value::from(bytes)])?;
    assert_ne!(reconstructed, original);
    assert_eq!(original.sql(), "SELECT ?, ?");
    assert_eq!(
        original.parameters().as_slice(),
        &[Value::from("Qyra"), Value::from(vec![1_u8, 2, 3])],
    );
    assert_eq!(
        reconstructed.parameters().get(0).and_then(Value::as_str),
        Some("Qyra changed")
    );
    assert_eq!(
        reconstructed.parameters().get(1).and_then(Value::as_bytes),
        Some(&[1_u8, 2, 3, 4][..]),
    );
    Ok(())
}

#[test]
fn preserves_structural_equality_across_foundational_representations() -> Result<(), Box<dyn Error>>
{
    let left = Value::from("Qyra");
    let right = Value::Text(String::from("Qyra"));
    assert_eq!(left, right);
    let mut parameters = Parameters::with_capacity(16);
    parameters.push(left);
    let left = parameters;
    let right = Parameters::from(vec![right]);
    assert_eq!(left, right);
    let left = CompiledStatement::new(Dialect::Postgres, "SELECT $1", left)?;
    let right = CompiledStatement::new(Dialect::Postgres, String::from("SELECT $1"), right)?;
    assert_eq!(left, right);
    assert_ne!(
        left,
        CompiledStatement::new(Dialect::Sqlite, "SELECT $1", right.parameters().clone())?,
    );
    assert_ne!(
        left,
        CompiledStatement::new(Dialect::Postgres, " SELECT $1", right.parameters().clone())?,
    );
    Ok(())
}

#[test]
fn distinguishes_statements_by_parameter_order_and_type() -> Result<(), Box<dyn Error>> {
    assert_ne!(Value::Int32(42), Value::Int64(42));
    let original = Parameters::from(vec![Value::Int32(42), Value::Int32(7), Value::Int32(42)]);
    let statement =
        CompiledStatement::new(Dialect::Postgres, "SELECT $1, $2, $3", original.clone())?;
    for values in [
        vec![Value::Int32(7), Value::Int32(42), Value::Int32(42)],
        vec![Value::Int64(42), Value::Int32(7), Value::Int32(42)],
        vec![Value::Int32(42), Value::Int32(7)],
        vec![Value::Int32(42), Value::Int32(7), Value::Int32(8)],
    ] {
        let parameters = Parameters::from(values);
        assert_ne!(parameters, original);
        assert_ne!(
            CompiledStatement::new(Dialect::Postgres, statement.sql(), parameters)?,
            statement,
        );
    }
    Ok(())
}

#[test]
fn preserves_null_equality_across_foundational_representations() -> Result<(), Box<dyn Error>> {
    let cases = [
        (Value::null(), Value::null(), true),
        (
            Value::typed_null(DataType::Int32),
            Value::from(None::<i32>),
            true,
        ),
        (
            Value::typed_null(DataType::Int32),
            Value::typed_null(DataType::Text),
            false,
        ),
        (Value::typed_null(DataType::Int32), Value::null(), false),
    ];
    for (left, right, expected) in cases {
        assert_eq!(left == right, expected);
        let left = Parameters::from(vec![left]);
        let right = Parameters::from(vec![right]);
        assert_eq!(left == right, expected);
        let left = CompiledStatement::new(Dialect::Sqlite, "SELECT ?", left)?;
        let right = CompiledStatement::new(Dialect::Sqlite, "SELECT ?", right)?;
        assert_eq!(left == right, expected);
    }
    Ok(())
}

#[test]
fn preserves_floating_point_equality_across_foundational_representations()
-> Result<(), Box<dyn Error>> {
    let cases = [
        (Value::Float32(f32::NAN), Value::Float32(f32::NAN), false),
        (Value::Float64(f64::NAN), Value::Float64(f64::NAN), false),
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
        (
            Value::Float32(f32::NEG_INFINITY),
            Value::Float32(f32::NEG_INFINITY),
            true,
        ),
        (
            Value::Float64(f64::NEG_INFINITY),
            Value::Float64(f64::NEG_INFINITY),
            true,
        ),
    ];
    for (left, right, expected) in cases {
        assert_eq!(left == right, expected);
        let left = Parameters::from(vec![left]);
        let right = Parameters::from(vec![right]);
        assert_eq!(left == right, expected);
        let left = CompiledStatement::new(Dialect::MySql, "SELECT ?", left)?;
        let right = CompiledStatement::new(Dialect::MySql, "SELECT ?", right)?;
        assert_eq!(left == right, expected);
    }
    Ok(())
}

#[test]
fn supports_standard_error_contracts_for_all_foundational_errors() {
    let error: ParseDialectError = "unsupported".parse::<Dialect>().unwrap_err();
    assert_error_traits(&error);
    let error = ValueConversionError::TypeMismatch {
        expected: DataType::Int64,
        actual: DataType::Int32,
    };
    assert_error_traits(&error);
    assert_error_traits(&CompiledStatementError::EmptySql);
}

#[test]
fn preserves_capability_owned_error_classification() -> Result<(), Box<dyn Error>> {
    let error: ParseDialectError = "SYNTHETIC-SECRET-DIALECT".parse::<Dialect>().unwrap_err();
    assert_eq!(error.to_string(), "unsupported SQL dialect");
    assert_eq!(format!("{error:?}"), "ParseDialectError");
    assert_eq!(format!("{error:#?}"), "ParseDialectError");
    let statement = CompiledStatement::new(
        Dialect::Postgres,
        "SELECT 1",
        vec![
            Value::from("SYNTHETIC-SECRET-VALUE"),
            Value::typed_null(DataType::Text),
            Value::null(),
        ],
    )?;
    let (_, _, parameters) = statement.into_parts();
    let mut iter = parameters.into_iter();
    let error = i64::try_from(iter.next().expect("text parameter")).unwrap_err();
    assert_eq!(
        error,
        ValueConversionError::TypeMismatch {
            expected: DataType::Int64,
            actual: DataType::Text
        },
    );
    assert_eq!(error.to_string(), "expected int64, found text");
    assert!(!format!("{error:?}").contains("SYNTHETIC-SECRET"));
    assert!(!format!("{error:#?}").contains("SYNTHETIC-SECRET"));
    let error = i32::try_from(iter.next().expect("typed NULL")).unwrap_err();
    assert_eq!(
        error,
        ValueConversionError::UnexpectedNull {
            expected: DataType::Int32,
            null_type: Some(DataType::Text),
        },
    );
    assert_eq!(
        error.to_string(),
        "expected int32, found SQL NULL (intended type: text)"
    );
    let error = i32::try_from(iter.next().expect("untyped NULL")).unwrap_err();
    assert_eq!(
        error,
        ValueConversionError::UnexpectedNull {
            expected: DataType::Int32,
            null_type: None
        },
    );
    assert_eq!(error.to_string(), "expected int32, found untyped SQL NULL");
    let error = CompiledStatement::new(Dialect::Postgres, " \t", Parameters::new()).unwrap_err();
    assert_eq!(error, CompiledStatementError::EmptySql);
    assert_eq!(error.to_string(), "SQL text must not be empty");
    assert_eq!(format!("{error:?}"), "EmptySql");
    let error = CompiledStatement::new(
        Dialect::Postgres,
        "SELECT 'SYNTHETIC-SECRET-SQL\0'",
        vec![Value::from("SYNTHETIC-SECRET-VALUE")],
    )
    .unwrap_err();
    assert_eq!(error, CompiledStatementError::ContainsNul);
    assert_eq!(
        error.to_string(),
        "SQL text must not contain NUL characters"
    );
    assert_eq!(format!("{error:?}"), "ContainsNul");
    assert_eq!(format!("{error:#?}"), "ContainsNul");
    Ok(())
}

#[test]
fn preserves_foundational_error_source_behavior() {
    let error = "unsupported".parse::<Dialect>().unwrap_err();
    assert!(error.source().is_none());
    for value in [
        Value::from("Qyra"),
        Value::typed_null(DataType::Text),
        Value::null(),
    ] {
        let error = i32::try_from(value).unwrap_err();
        assert!(error.source().is_none());
    }
    for sql in ["", "SELECT\0 1"] {
        let error = CompiledStatement::new(Dialect::Postgres, sql, Parameters::new()).unwrap_err();
        assert!(error.source().is_none());
    }
}

#[test]
fn redacts_sensitive_data_across_foundational_representations() -> Result<(), Box<dyn Error>> {
    let cases = [
        (Value::Boolean(true), "Boolean(<redacted>)"),
        (Value::Int8(-8_i8), "Int8(<redacted>)"),
        (Value::Int16(-16_i16), "Int16(<redacted>)"),
        (Value::Int32(-32_i32), "Int32(<redacted>)"),
        (Value::Int64(-64_i64), "Int64(<redacted>)"),
        (Value::UInt8(8_u8), "UInt8(<redacted>)"),
        (Value::UInt16(16_u16), "UInt16(<redacted>)"),
        (Value::UInt32(32_u32), "UInt32(<redacted>)"),
        (Value::UInt64(64_u64), "UInt64(<redacted>)"),
        (Value::Float32(1.25_f32), "Float32(<redacted>)"),
        (Value::Float64(2.5_f64), "Float64(<redacted>)"),
        (
            Value::Text(String::from("SYNTHETIC-SECRET-VALUE")),
            "Text(<redacted>)",
        ),
        (Value::Binary(vec![91_u8, 92, 93]), "Binary(<redacted>)"),
        (Value::typed_null(DataType::Text), "Null(Some(Text))"),
        (Value::null(), "Null(None)"),
    ];
    for (value, expected) in &cases {
        assert_eq!(format!("{value:?}"), *expected);
    }
    let mut parameters = Parameters::with_capacity(32);
    parameters.extend(cases.into_iter().map(|(value, _)| value));
    assert_eq!(format!("{parameters:?}"), "Parameters { len: 15 }");
    for (dialect, expected) in [
        (Dialect::Postgres, "Postgres"),
        (Dialect::Sqlite, "Sqlite"),
        (Dialect::MySql, "MySql"),
    ] {
        let statement =
            CompiledStatement::new(dialect, "SELECT 'SYNTHETIC-SECRET-SQL'", parameters.clone())?;
        assert_eq!(
            format!("{statement:?}"),
            format!(
                "CompiledStatement {{ dialect: {expected}, sql: <redacted>, parameter_count: 15 }}"
            ),
        );
        assert_eq!(
            format!("{:?}", statement.parameters()),
            "Parameters { len: 15 }"
        );
    }
    Ok(())
}

#[test]
fn redacts_sensitive_data_under_alternate_debug() -> Result<(), Box<dyn Error>> {
    let cases = [
        (Value::Boolean(true), "Boolean(<redacted>)"),
        (Value::Int8(-8_i8), "Int8(<redacted>)"),
        (Value::Int16(-16_i16), "Int16(<redacted>)"),
        (Value::Int32(-32_i32), "Int32(<redacted>)"),
        (Value::Int64(-64_i64), "Int64(<redacted>)"),
        (Value::UInt8(8_u8), "UInt8(<redacted>)"),
        (Value::UInt16(16_u16), "UInt16(<redacted>)"),
        (Value::UInt32(32_u32), "UInt32(<redacted>)"),
        (Value::UInt64(64_u64), "UInt64(<redacted>)"),
        (Value::Float32(1.25_f32), "Float32(<redacted>)"),
        (Value::Float64(2.5_f64), "Float64(<redacted>)"),
        (
            Value::Text(String::from("SYNTHETIC-SECRET-VALUE")),
            "Text(<redacted>)",
        ),
        (Value::Binary(vec![91_u8, 92, 93]), "Binary(<redacted>)"),
        (Value::typed_null(DataType::Text), "Null(Some(Text))"),
        (Value::null(), "Null(None)"),
    ];
    for (value, expected) in &cases {
        assert_eq!(format!("{value:#?}"), *expected);
    }
    let mut parameters = Parameters::with_capacity(32);
    parameters.extend(cases.into_iter().map(|(value, _)| value));
    assert_eq!(format!("{parameters:#?}"), "Parameters { len: 15 }");
    for (dialect, expected) in [
        (Dialect::Postgres, "Postgres"),
        (Dialect::Sqlite, "Sqlite"),
        (Dialect::MySql, "MySql"),
    ] {
        let statement =
            CompiledStatement::new(dialect, "SELECT 'SYNTHETIC-SECRET-SQL'", parameters.clone())?;
        assert_eq!(
            format!("{statement:#?}"),
            format!(
                "CompiledStatement {{ dialect: {expected}, sql: <redacted>, parameter_count: 15 }}"
            ),
        );
        assert_eq!(
            format!("{:#?}", statement.parameters()),
            "Parameters { len: 15 }"
        );
    }
    Ok(())
}

#[test]
fn redacts_sensitive_data_inside_nested_diagnostics() -> Result<(), Box<dyn Error>> {
    let values = vec![
        Value::from("SYNTHETIC-SECRET-VALUE"),
        Value::from(vec![91_u8, 92, 93]),
        Value::typed_null(DataType::Text),
        Value::null(),
    ];
    let debug = format!("{values:?}");
    assert_eq!(
        debug,
        "[Text(<redacted>), Binary(<redacted>), Null(Some(Text)), Null(None)]"
    );
    let alternate_debug = format!("{values:#?}");
    assert_eq!(
        alternate_debug,
        "[\n    Text(<redacted>),\n    Binary(<redacted>),\n    Null(Some(Text)),\n    Null(None),\n]",
    );
    let parameters = Parameters::from(values);
    assert_eq!(format!("{:?}", [&parameters]), "[Parameters { len: 4 }]");
    assert_eq!(
        format!("{:#?}", [&parameters]),
        "[\n    Parameters { len: 4 },\n]"
    );
    let statement = CompiledStatement::new(
        Dialect::Postgres,
        "SELECT 'SYNTHETIC-SECRET-SQL'",
        parameters,
    )?;
    let statements = [statement];
    let debug = format!("{statements:?}");
    let alternate_debug = format!("{statements:#?}");
    assert_eq!(
        debug,
        "[CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 4 }]",
    );
    assert_eq!(
        alternate_debug,
        "[\n    CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 4 },\n]",
    );
    Ok(())
}
