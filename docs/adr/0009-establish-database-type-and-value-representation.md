# ADR-0009: Establish Database Type and Value Representation

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** core
- **Related PRDs:** [PRD-0001](../prd/0001-qyra.md), [PRD-0002](../prd/0002-core.md)
- **Related ADRs:** [ADR-0002](0002-establish-crate-dependency-boundaries.md), [ADR-0007](0007-establish-core-architectural-boundaries.md), [ADR-0008](0008-establish-sql-dialect-representation.md)

## Context

Qyra consists of multiple independently implemented components that require consistent representations of database types and values.

SQL query construction requires parameter values and logical type information. Database drivers require representations suitable for backend-specific encoding and decoding. Object-relational mapping and schema management require consistent type information across database operations.

Different relational database engines expose different type systems, storage representations, conversion rules, and NULL semantics.

Without shared representations, individual Qyra components may introduce incompatible types, duplicated conversion logic, unnecessary backend coupling, and inconsistent behavior.

PRD-0002 establishes the following foundational requirements:

- Separate logical database type and value representations.
- Backend-independent database types and values.
- Owned-first value semantics.
- Typed and untyped SQL NULL.
- Predictable primitive conversions.
- Meaningful errors for fallible operations.
- Protection against unintended sensitive value disclosure.
- Zero initial external dependencies.

A shared type and value model is required to satisfy these requirements while preserving the architectural boundaries established in ADR-0007.

## Decision

Qyra adopts separate, backend-independent, non-exhaustive enumerations named `DataType` and `Value` within `qyra-core`.

`DataType` describes the logical type of database data.

`Value` represents actual owned database data and optional logical type information for SQL NULL.

The representations must remain independent of backend-specific SQL type names, storage formats, wire protocol identifiers, SQL compilation, and concrete database execution.

### Module Organization

The logical type and database value capabilities are implemented as separate top-level modules.

| Responsibility          | Source File                        | Module     |
| ----------------------- | ---------------------------------- | ---------- |
| Logical database types  | `crates/qyra-core/src/datatype.rs` | `datatype` |
| Database values         | `crates/qyra-core/src/value.rs`    | `value`    |
| Value conversion errors | `crates/qyra-core/src/value.rs`    | `value`    |

The approved public type names are:

| Responsibility         | Public Type            |
| ---------------------- | ---------------------- |
| Logical database type  | `DataType`             |
| Database value         | `Value`                |
| Value conversion error | `ValueConversionError` |

Conversion implementations and associated conversion errors initially remain within the value module.

Additional submodules may be introduced when concrete implementation complexity justifies them, following ADR-0007.

### Internal Dependency Direction

The database value representation may depend on the logical type representation.

The logical type representation must not depend on the database value representation.

```mermaid
graph TD
    VALUE[Value]
    DATATYPE[DataType]
    DIALECT[Dialect]
    STD[Rust Standard Library]

    VALUE --> DATATYPE
    VALUE --> STD
    DATATYPE --> STD
    DIALECT --> STD
```

Arrows represent permitted dependencies.

Neither `DataType` nor `Value` requires a dependency on `Dialect`.

Backend-specific type compatibility must be evaluated by the responsible consuming component rather than embedded within foundational representations.

### Logical Database Type Representation

The `DataType` enumeration represents backend-independent logical database types.

The initial representation contains 13 unit variants.

| Category         | Variant   | Associated Rust Type |
| ---------------- | --------- | -------------------- |
| Boolean          | `Boolean` | `bool`               |
| Signed integer   | `Int8`    | `i8`                 |
| Signed integer   | `Int16`   | `i16`                |
| Signed integer   | `Int32`   | `i32`                |
| Signed integer   | `Int64`   | `i64`                |
| Unsigned integer | `UInt8`   | `u8`                 |
| Unsigned integer | `UInt16`  | `u16`                |
| Unsigned integer | `UInt32`  | `u32`                |
| Unsigned integer | `UInt64`  | `u64`                |
| Floating-point   | `Float32` | `f32`                |
| Floating-point   | `Float64` | `f64`                |
| Text             | `Text`    | `String`             |
| Binary           | `Binary`  | `Vec<u8>`            |

Numeric widths represent logical bit widths rather than backend-specific storage sizes or SQL type aliases.

The logical type representation must not imply that every supported database engine provides a directly corresponding physical type.

Backend-specific type mapping, encoding, decoding, and compatibility verification remain the responsibilities of the appropriate compiler or database driver.

Unsupported backend conversions must not silently truncate, overflow, reinterpret, or otherwise lose information.

### Logical Type Boundaries

The `DataType` enumeration must not represent complete database column definitions.

The following information remains outside the initial logical type representation:

- Column names.
- Column nullability constraints.
- Maximum text and binary lengths.
- Primary key constraints.
- Unique constraints.
- Foreign key constraints.
- Default expressions.
- Index definitions.
- Backend-specific SQL type names.
- Backend-specific wire protocol identifiers.
- Database storage characteristics.

Logical type identity must remain separate from schema metadata and backend-specific type descriptors.

Schema-specific type descriptors and constraints will be established through the appropriate Incant and Epoch requirements.

### Canonical Logical Type Names

Each logical type has a stable, descriptive lowercase textual representation.

| Variant   | Canonical String |
| --------- | ---------------- |
| `Boolean` | `boolean`        |
| `Int8`    | `int8`           |
| `Int16`   | `int16`          |
| `Int32`   | `int32`          |
| `Int64`   | `int64`          |
| `UInt8`   | `uint8`          |
| `UInt16`  | `uint16`         |
| `UInt32`  | `uint32`         |
| `UInt64`  | `uint64`         |
| `Float32` | `float32`        |
| `Float64` | `float64`        |
| `Text`    | `text`           |
| `Binary`  | `binary`         |

Canonical identifiers describe Qyra logical types and must not be interpreted as dialect-specific SQL type names.

For example, Qyra's `int8` identifies an eight-bit signed integer, independently of any database-specific meaning assigned to the same textual identifier.

The canonical representation must be allocation-free.

Changes to established canonical identifiers must be evaluated as potential public API compatibility changes.

### Logical Type Classification

The following inherent methods are approved for `DataType`.

| Method                | Receiver | Return Type    | Responsibility                                |
| --------------------- | -------- | -------------- | --------------------------------------------- |
| `as_str`              | `self`   | `&'static str` | Return the canonical logical type identifier. |
| `is_boolean`          | `self`   | `bool`         | Identify the Boolean type.                    |
| `is_integer`          | `self`   | `bool`         | Identify signed and unsigned integer types.   |
| `is_signed_integer`   | `self`   | `bool`         | Identify signed integer types.                |
| `is_unsigned_integer` | `self`   | `bool`         | Identify unsigned integer types.              |
| `is_float`            | `self`   | `bool`         | Identify floating-point types.                |
| `is_numeric`          | `self`   | `bool`         | Identify integer and floating-point types.    |
| `is_text`             | `self`   | `bool`         | Identify the text type.                       |
| `is_binary`           | `self`   | `bool`         | Identify the binary type.                     |

Classification follows these rules:

- Signed and unsigned integer types are classified as integer types.
- Integer and floating-point types are classified as numeric types.
- Boolean is not classified as numeric.
- Text is not classified as numeric.
- Binary is not classified as numeric.
- Backend-specific storage behavior must not affect logical type classification.

The approved methods must be public, allocation-free, and constant functions.

They must use `#[must_use]` where appropriate and include concise behavioral documentation.

Methods exposing physical storage sizes, backend-specific SQL names, or backend compatibility are excluded.

A logical bit-width accessor is deferred until concrete consumer requirements justify it.

### Database Value Representation

The `Value` enumeration represents owned database data.

Each concrete value variant corresponds to a logical `DataType` variant.

| Value Variant | Payload            | Logical Type                   |
| ------------- | ------------------ | ------------------------------ |
| `Boolean`     | `bool`             | `DataType::Boolean`            |
| `Int8`        | `i8`               | `DataType::Int8`               |
| `Int16`       | `i16`              | `DataType::Int16`              |
| `Int32`       | `i32`              | `DataType::Int32`              |
| `Int64`       | `i64`              | `DataType::Int64`              |
| `UInt8`       | `u8`               | `DataType::UInt8`              |
| `UInt16`      | `u16`              | `DataType::UInt16`             |
| `UInt32`      | `u32`              | `DataType::UInt32`             |
| `UInt64`      | `u64`              | `DataType::UInt64`             |
| `Float32`     | `f32`              | `DataType::Float32`            |
| `Float64`     | `f64`              | `DataType::Float64`            |
| `Text`        | `String`           | `DataType::Text`               |
| `Binary`      | `Vec<u8>`          | `DataType::Binary`             |
| `Null`        | `Option<DataType>` | Optional intended logical type |

The initial representation contains 13 concrete value variants and one NULL variant.

Concrete value variant names must remain consistent with their corresponding logical type variant names.

The value representation must preserve actual data without performing implicit backend-specific conversion or SQL literal construction.

### Enumeration Extensibility

Both `DataType` and `Value` must use the `#[non_exhaustive]` attribute.

This permits future introduction of additional logical types and database value variants without requiring existing external consumers to update exhaustive matches solely because a variant was added.

External consumers must account for potentially unsupported or newly introduced variants.

Unsupported variants must be handled explicitly rather than silently converted into unrelated representations.

Non-exhaustiveness does not eliminate all potential compatibility concerns associated with introducing new types.

Numeric discriminants, enumeration declaration order, and memory layout are not part of the public API contract.

### Ownership Semantics

The database value representation adopts owned-first semantics.

| Data Category     | Representation                | Ownership    |
| ----------------- | ----------------------------- | ------------ |
| Boolean           | `bool`                        | Inline value |
| Signed integers   | Fixed-width signed integers   | Inline value |
| Unsigned integers | Fixed-width unsigned integers | Inline value |
| Floating-point    | `f32`, `f64`                  | Inline value |
| Text              | `String`                      | Owned        |
| Binary            | `Vec<u8>`                     | Owned        |
| NULL metadata     | `Option<DataType>`            | Inline value |

The initial representation must not require explicit lifetime parameters for stored data.

Borrowing accessors may expose references to owned payloads without transferring ownership.

Consuming conversions may transfer owned payloads without unnecessary cloning or allocation.

The following representations are deferred:

- Borrowed database value enumerations.
- Copy-on-write value representations.
- Reference-counted value storage.
- Custom shared buffer abstractions.

These representations may be considered when measurable performance requirements justify their introduction.

### SQL NULL Representation

SQL NULL is represented through a single `Null` variant containing `Option<DataType>`.

| Representation                       | Meaning                                               |
| ------------------------------------ | ----------------------------------------------------- |
| `Value::Null(None)`                  | Untyped SQL NULL.                                     |
| `Value::Null(Some(DataType::Int32))` | SQL NULL with an intended 32-bit signed integer type. |
| `Value::Null(Some(DataType::Text))`  | SQL NULL with an intended text type.                  |

The following rules apply:

- Untyped NULL contains no intended logical type.
- Typed NULL preserves its intended logical type.
- NULL does not contain a concrete data payload.
- `DataType` does not contain a dedicated NULL variant.
- Empty text is not NULL.
- Empty binary data is not NULL.
- Numeric zero is not NULL.
- Boolean false is not NULL.

SQL NULL must remain distinct from the absence of a value within a Rust API.

An absent `Option<Value>` represents a value that has not been provided.

An existing `Value::Null` represents an explicitly supplied SQL NULL.

Consumers must not treat these situations as interchangeable.

Backend-specific NULL encoding and type inference remain the responsibility of the appropriate database driver.

When an untyped NULL cannot be resolved into an acceptable backend representation, the responsible component must return a meaningful error.

### Logical Type Identification

The database value representation must expose its logical type through `data_type`.

The approved return type is `Option<DataType>`.

| Value Category | Logical Type Result         |
| -------------- | --------------------------- |
| Concrete value | Corresponding logical type. |
| Typed NULL     | Intended logical type.      |
| Untyped NULL   | No logical type.            |

The method reports the represented or intended logical type, not whether the value contains a concrete payload.

Consumers requiring NULL detection must use the appropriate NULL predicate.

The logical type accessor must not perform backend-specific type resolution or value conversion.

### NULL Construction and Identification

The following inherent methods are approved for NULL construction and identification.

| Method            | Receiver or Input | Return Type        | Responsibility                                       |
| ----------------- | ----------------- | ------------------ | ---------------------------------------------------- |
| `data_type`       | `&self`           | `Option<DataType>` | Return the represented or intended logical type.     |
| `null`            | None              | `Self`             | Construct an untyped SQL NULL.                       |
| `typed_null`      | `DataType`        | `Self`             | Construct a typed SQL NULL.                          |
| `is_null`         | `&self`           | `bool`             | Identify either form of SQL NULL.                    |
| `is_typed_null`   | `&self`           | `bool`             | Identify SQL NULL with intended type information.    |
| `is_untyped_null` | `&self`           | `bool`             | Identify SQL NULL without intended type information. |

These methods must be allocation-free and must not panic.

Constant functions should be used where supported by the declared minimum supported Rust version.

Return values must use `#[must_use]` where appropriate.

### Primitive Conversion Strategy

Infallible conversion from supported Rust types into database values must use standard `From` trait implementations.

| Source Type | Resulting Value Variant |
| ----------- | ----------------------- |
| `bool`      | `Boolean`               |
| `i8`        | `Int8`                  |
| `i16`       | `Int16`                 |
| `i32`       | `Int32`                 |
| `i64`       | `Int64`                 |
| `u8`        | `UInt8`                 |
| `u16`       | `UInt16`                |
| `u32`       | `UInt32`                |
| `u64`       | `UInt64`                |
| `f32`       | `Float32`               |
| `f64`       | `Float64`               |
| `String`    | `Text`                  |
| `&str`      | `Text`                  |
| `Vec<u8>`   | `Binary`                |
| `&[u8]`     | `Binary`                |

Conversion must preserve the logical identity and contents of the source value.

Owned text and binary conversions must transfer ownership without unnecessary cloning.

Borrowed text and binary conversions must copy the source data into owned storage.

Infallible conversions must not introduce implicit numeric narrowing, widening, parsing, or backend-specific normalization.

The following source types are deferred:

- `isize` and `usize`.
- `i128` and `u128`.
- `char`.
- Fixed-size arrays.
- Arbitrary collections.
- Arbitrary serializable types.
- External library data types.

Additional conversions must be justified by concrete requirements.

### Optional Value Conversion Strategy

Optional Rust values must preserve intended logical type information when converted into SQL NULL.

Type-specific `From<Option<T>>` implementations must be provided for the approved primitive and owned data types.

| Source Value              | Resulting Database Value                               |
| ------------------------- | ------------------------------------------------------ |
| Present Boolean           | Concrete Boolean value.                                |
| Present signed integer    | Corresponding concrete signed integer value.           |
| Present unsigned integer  | Corresponding concrete unsigned integer value.         |
| Present floating-point    | Corresponding concrete floating-point value.           |
| Present owned text        | Concrete text value.                                   |
| Present owned binary data | Concrete binary value.                                 |
| Absent Boolean            | Typed NULL with Boolean metadata.                      |
| Absent integer            | Typed NULL with corresponding integer metadata.        |
| Absent floating-point     | Typed NULL with corresponding floating-point metadata. |
| Absent owned text         | Typed NULL with text metadata.                         |
| Absent owned binary data  | Typed NULL with binary metadata.                       |

A present optional value must behave consistently with its corresponding non-optional conversion.

An absent optional value must preserve the intended logical type.

A blanket conversion that discards logical type information and produces untyped NULL is not permitted.

The initial design must not introduce generalized conversion or type-identification traits solely to reduce implementation boilerplate.

Optional conversions for borrowed source types may be evaluated separately when required.

### Value Extraction Strategy

Database value extraction must be strict and type-preserving.

Extraction obtains the payload already represented by a concrete database value.

Extraction must not implicitly cast, parse, reinterpret, or otherwise convert between unrelated logical types.

For example:

| Represented Type | Requested Type         | Result                 |
| ---------------- | ---------------------- | ---------------------- |
| `Int32`          | `i32`                  | Successful extraction. |
| `Int32`          | `i64`                  | Type mismatch.         |
| `UInt64`         | `i32`                  | Type mismatch.         |
| `Text`           | `i32`                  | Type mismatch.         |
| `Text`           | `String`               | Successful extraction. |
| Typed NULL       | Non-nullable Rust type | Unexpected NULL.       |
| Untyped NULL     | Non-nullable Rust type | Unexpected NULL.       |

Even potentially lossless numeric widening must remain explicit rather than occurring implicitly during extraction.

General-purpose casting is excluded from the initial foundation scope.

### Non-Consuming Value Access

The following inherent accessors are approved for non-consuming extraction.

| Method     | Receiver | Return Type     |
| ---------- | -------- | --------------- |
| `as_bool`  | `&self`  | `Option<bool>`  |
| `as_i8`    | `&self`  | `Option<i8>`    |
| `as_i16`   | `&self`  | `Option<i16>`   |
| `as_i32`   | `&self`  | `Option<i32>`   |
| `as_i64`   | `&self`  | `Option<i64>`   |
| `as_u8`    | `&self`  | `Option<u8>`    |
| `as_u16`   | `&self`  | `Option<u16>`   |
| `as_u32`   | `&self`  | `Option<u32>`   |
| `as_u64`   | `&self`  | `Option<u64>`   |
| `as_f32`   | `&self`  | `Option<f32>`   |
| `as_f64`   | `&self`  | `Option<f64>`   |
| `as_str`   | `&self`  | `Option<&str>`  |
| `as_bytes` | `&self`  | `Option<&[u8]>` |

The accessors follow these rules:

- Return the payload when the represented concrete variant matches the requested type.
- Return `None` when the represented type does not match.
- Return `None` for typed and untyped SQL NULL.
- Copy inline primitive payloads without consuming the value.
- Borrow text and binary payloads without cloning.
- Perform no heap allocation.
- Perform no implicit type conversion.
- Do not panic.

Accessors must include concise documentation describing successful extraction and conditions under which `None` is returned.

Constant functions should be used where compatible with the declared minimum supported Rust version.

### Consuming Value Extraction

Consuming extraction must use standard `TryFrom<Value>` implementations.

The approved extraction targets are:

| Category          | Target Types              |
| ----------------- | ------------------------- |
| Boolean           | `bool`                    |
| Signed integers   | `i8`, `i16`, `i32`, `i64` |
| Unsigned integers | `u8`, `u16`, `u32`, `u64` |
| Floating-point    | `f32`, `f64`              |
| Text              | `String`                  |
| Binary            | `Vec<u8>`                 |

Successful consuming extraction must return the represented concrete payload.

Owned text and binary payloads must transfer ownership without unnecessary allocation or cloning.

Failed consuming extraction must return `ValueConversionError`.

The conversion must distinguish mismatched concrete types from SQL NULL.

Additional inherent consuming accessors using the `into_*` naming convention are not required within the initial implementation.

Conversions directly into optional Rust extraction targets remain deferred until concrete consumer requirements establish their NULL and type compatibility semantics.

### Value Conversion Error Representation

Fallible value extraction uses a dedicated error enumeration named `ValueConversionError`.

The error belongs to the database value capability and is initially defined within `value.rs`.

The approved error variants are:

| Variant          | Responsibility                                              | Required Information                                   |
| ---------------- | ----------------------------------------------------------- | ------------------------------------------------------ |
| `TypeMismatch`   | Requested type differs from represented concrete type.      | Expected logical type and actual logical type.         |
| `UnexpectedNull` | SQL NULL cannot be extracted into a non-nullable Rust type. | Expected logical type and optional intended NULL type. |

Error classification follows these rules:

- A mismatched concrete value produces `TypeMismatch`.
- Typed NULL produces `UnexpectedNull`.
- Untyped NULL produces `UnexpectedNull`.
- NULL must not be reported as an ordinary concrete type mismatch.
- Type metadata must remain available without retaining the actual database value.

The error representation must:

- Require no external dependencies.
- Avoid unnecessary heap allocation.
- Implement `std::fmt::Debug`.
- Implement `std::fmt::Display` manually.
- Implement `std::error::Error` manually.
- Provide meaningful diagnostic information.
- Avoid retaining concrete database payloads.
- Avoid unintentionally exposing sensitive database values.

The errors do not require underlying error sources because the conversion failures originate directly from the represented value and requested type.

The exact associated field names, additional trait derivations, extensibility attributes, and diagnostic message wording must be reviewed before implementation.

Numeric overflow, arbitrary casting, parsing, and backend-specific conversion errors are excluded until corresponding operations are introduced.

### Logical Type Trait Implementations

The `DataType` enumeration must derive the following standard-library traits.

| Trait       | Responsibility                     |
| ----------- | ---------------------------------- |
| `Debug`     | Developer-facing type diagnostics. |
| `Clone`     | Explicit duplication.              |
| `Copy`      | Lightweight value semantics.       |
| `PartialEq` | Equality comparison.               |
| `Eq`        | Complete equality semantics.       |
| `Hash`      | Support hashed collections.        |

Equality and hashing must reflect logical type identity.

The following trait must be implemented manually.

| Trait               | Responsibility                                |
| ------------------- | --------------------------------------------- |
| `std::fmt::Display` | Format the canonical logical type identifier. |

The `Display` implementation must produce the same textual representation as `as_str`.

The following trait implementations are excluded or deferred.

| Trait        | Decision | Reason                                                         |
| ------------ | -------- | -------------------------------------------------------------- |
| `Default`    | Excluded | Logical types must be selected explicitly.                     |
| `PartialOrd` | Excluded | Logical types have no required natural ordering.               |
| `Ord`        | Excluded | No total ordering is required.                                 |
| `FromStr`    | Deferred | No concrete logical type parsing requirement exists initially. |

Additional trait implementations require justified consumer requirements.

### Database Value Trait Implementations

The `Value` enumeration must derive the following traits.

| Trait       | Responsibility                                   |
| ----------- | ------------------------------------------------ |
| `Clone`     | Support explicit duplication of database values. |
| `PartialEq` | Support structural value comparison.             |

The following traits must be implemented manually where applicable.

| Trait                                      | Responsibility                                                 |
| ------------------------------------------ | -------------------------------------------------------------- |
| `std::fmt::Debug`                          | Provide redacted developer-facing diagnostics.                 |
| `From<T>`                                  | Provide infallible conversion from approved Rust source types. |
| `From<Option<T>>`                          | Provide typed optional value conversion.                       |
| `TryFrom<Value>` for approved target types | Provide strict consuming extraction.                           |

The following trait implementations are excluded.

| Trait        | Reason                                                                           |
| ------------ | -------------------------------------------------------------------------------- |
| `Copy`       | Text and binary variants own heap-allocated data.                                |
| `Eq`         | Floating-point values do not satisfy complete equality semantics.                |
| `Hash`       | No custom floating-point hashing semantics are established.                      |
| `PartialOrd` | Database values have no required cross-type ordering.                            |
| `Ord`        | No consistent total ordering is established.                                     |
| `Display`    | Avoid accidental payload disclosure and confusion with SQL literal construction. |
| `Default`    | Concrete values and SQL NULL must be selected explicitly.                        |

Additional trait implementations must not be introduced solely for convenience without evaluating their semantic implications.

### Value Equality Semantics

Database value equality follows ordinary Rust structural equality.

The following rules apply:

- Concrete values with identical variants and equal payloads compare equally.
- Different concrete variants compare unequally.
- Numeric values with different logical types compare unequally.
- Text equality follows ordinary Rust string equality.
- Binary equality follows ordinary Rust byte sequence equality.
- Typed NULL values compare equally when their intended logical types are equal.
- Untyped NULL values compare equally with other untyped NULL values.
- Typed and untyped NULL values compare unequally.
- Typed NULL values with different intended logical types compare unequally.
- Floating-point values follow ordinary Rust floating-point equality.

For example:

| Comparison                             | Result    |
| -------------------------------------- | --------- |
| `Int32(42)` and `Int32(42)`            | Equal     |
| `Int32(42)` and `Int64(42)`            | Not equal |
| `Float64(0.0)` and `Float64(-0.0)`     | Equal     |
| `Float64(NaN)` and `Float64(NaN)`      | Not equal |
| Two NULL values typed as `Int32`       | Equal     |
| NULL typed as `Int32` and untyped NULL | Not equal |

Value equality represents Rust data comparison rather than SQL comparison.

It must not implement SQL three-valued logic, database collation behavior, backend-specific numeric coercion, or SQL NULL comparison semantics.

### Floating-Point Semantics

The database value representation must preserve the ordinary Rust floating-point value domain.

Supported floating-point values include:

- Finite values.
- Positive infinity.
- Negative infinity.
- NaN.
- Positive zero.
- Negative zero.
- Subnormal values.

Core must not silently normalize, reject, or reinterpret floating-point values solely because a particular database engine does not support them.

Backend compatibility checks remain the responsibility of the appropriate database driver.

The initial representation does not introduce custom floating-point wrappers, bitwise equality, total ordering, or approximate equality.

### Sensitive Value Diagnostics

The `Value` enumeration must implement `Debug` manually to prevent unintended disclosure of sensitive database payloads.

All concrete value payloads must be redacted by default.

Redaction applies to:

- Boolean values.
- Signed integers.
- Unsigned integers.
- Floating-point values.
- Text values.
- Binary values.

The diagnostic representation may expose logical type identity and NULL metadata.

It must not expose the original concrete payload through ordinary or alternate `Debug` formatting.

Illustrative diagnostic representations include:

| Value Category   | Diagnostic Representation |
| ---------------- | ------------------------- |
| Boolean          | `Boolean(<redacted>)`     |
| Signed integer   | `Int32(<redacted>)`       |
| Unsigned integer | `UInt64(<redacted>)`      |
| Floating-point   | `Float64(<redacted>)`     |
| Text             | `Text(<redacted>)`        |
| Binary           | `Binary(<redacted>)`      |
| Typed NULL       | `Null(Some(Int32))`       |
| Untyped NULL     | `Null(None)`              |

These examples establish the intended disclosure policy rather than finalized diagnostic formatting.

Exact diagnostic formatting must be confirmed before implementation.

Conversion errors may expose expected and actual logical type information but must not retain or disclose concrete database payloads.

Explicit extraction APIs remain available to consumers requiring intentional access to represented values.

Redacted diagnostics do not replace application-level responsibility for protecting sensitive values after explicit extraction.

### Extended Database Types

The initial logical type and value representations intentionally exclude extended database types.

Deferred types include:

| Type             | Reason                                                  |
| ---------------- | ------------------------------------------------------- |
| Decimal          | Requires an agreed exact decimal representation.        |
| UUID             | Requires an agreed UUID representation.                 |
| Date             | Requires defined calendar semantics.                    |
| Time             | Requires defined time semantics.                        |
| DateTime         | Requires defined date and time semantics.               |
| Timestamp        | Requires timezone and timestamp policies.               |
| Interval         | Requires duration and calendar semantics.               |
| JSON             | Requires an agreed JSON representation.                 |
| Array            | Requires element typing and dimensionality rules.       |
| Enumeration      | Requires enumeration metadata contracts.                |
| Composite        | Requires structured type metadata.                      |
| Network address  | Requires defined logical and backend mapping semantics. |
| Custom types     | Requires an extension and compatibility strategy.       |
| 128-bit integers | Requires justified backend mapping behavior.            |

Extended types may be introduced through subsequent approved requirements and architectural decisions.

Optional external library integrations must follow the dependency admission policy established in ADR-0007.

Core must not introduce unrelated specialized libraries solely to preserve an artificial zero-dependency constraint.

### Architectural Responsibility Boundaries

The logical type and database value representations establish shared foundational semantics rather than concrete database behavior.

| Responsibility                      | Owning Component                                |
| ----------------------------------- | ----------------------------------------------- |
| Logical database type identity      | `qyra-core`                                     |
| Owned database value representation | `qyra-core`                                     |
| SQL NULL representation             | `qyra-core`                                     |
| Primitive value conversion          | `qyra-core`                                     |
| Strict value extraction             | `qyra-core`                                     |
| Logical type classification         | `qyra-core`                                     |
| Redacted value diagnostics          | `qyra-core`                                     |
| SQL literal construction            | `qyra-incant`                                   |
| SQL type rendering                  | `qyra-incant`                                   |
| SQL casting expressions             | `qyra-incant`                                   |
| Schema metadata and constraints     | `qyra-epoch` and `qyra-incant`                  |
| Entity field mapping                | `qyra-bind`                                     |
| Backend-specific type compatibility | Responsible compiler or database driver         |
| Wire format encoding                | Database drivers                                |
| Backend-specific type identifiers   | Database drivers                                |
| Runtime database decoding           | Database drivers and future execution contracts |
| SQL comparison semantics            | Database engine                                 |

No backend-specific behavior may be introduced into `DataType` or `Value` solely for consumer convenience.

### Architectural Integration

The logical type and database value representations are consumed by other foundational capabilities and Qyra components.

```mermaid
graph TD
    STATEMENT[Compiled Statement]
    DIALECT[Dialect]
    PARAMETER[Bind Parameters]
    VALUE[Value]
    DATATYPE[DataType]

    STATEMENT --> DIALECT
    STATEMENT --> PARAMETER
    PARAMETER --> VALUE
    VALUE --> DATATYPE
```

Arrows represent a consuming capability's dependency on another capability.

This diagram establishes conceptual dependency direction rather than finalized parameter or compiled statement implementations.

Future bind parameter and compiled statement representations must preserve the approved logical type, value, ownership, and NULL semantics.

### Public API Exposure

The logical type and database value capabilities must provide explicit crate-root re-exports alongside public module-level access.

The approved public access paths are:

| Public Item            | Access Path                              |
| ---------------------- | ---------------------------------------- |
| Logical database type  | `qyra_core::DataType`                    |
| Logical database type  | `qyra_core::datatype::DataType`          |
| Database value         | `qyra_core::Value`                       |
| Database value         | `qyra_core::value::Value`                |
| Value conversion error | `qyra_core::ValueConversionError`        |
| Value conversion error | `qyra_core::value::ValueConversionError` |

Crate-root re-exports must be explicit.

Wildcard re-exports must not be introduced.

Internal conversion helpers and implementation details remain private unless an approved consumer requirement justifies broader visibility.

### Dependency Constraints

The logical type and database value capabilities must:

- Depend only on the Rust standard library.
- Introduce no external dependencies.
- Introduce no dependencies on other Qyra crates.
- Introduce no mandatory asynchronous runtime dependencies.
- Contain no unsafe code.

These constraints follow the architectural boundaries established in ADR-0007.

### Documentation Requirements

The logical type and database value capabilities must include concise module-level documentation.

Public API documentation must describe:

- Logical database type semantics.
- Supported logical type variants.
- Supported database value variants.
- Canonical logical type identifiers.
- Type classification behavior.
- Ownership semantics.
- Typed and untyped NULL behavior.
- Primitive conversions.
- Optional value conversions.
- Strict value extraction.
- Floating-point and equality semantics.
- Conversion error behavior.
- Diagnostic redaction policy.
- Backend compatibility responsibilities.

Usage examples should demonstrate:

- Logical type identification and classification.
- Construction of concrete database values.
- Primitive and optional conversions.
- Typed and untyped SQL NULL.
- Non-consuming value extraction.
- Consuming value extraction.
- Conversion failure handling.
- Explicit access to owned text and binary payloads.
- Redacted diagnostic formatting.

Executable documentation examples must be provided whenever practical.

### Verification Requirements

The logical type and database value capabilities must include applicable unit tests and documentation tests.

The following behaviors must be verified:

| Verification                        | Expected Behavior                                                                                |
| ----------------------------------- | ------------------------------------------------------------------------------------------------ |
| Logical type identity               | All 13 logical types can be represented and distinguished.                                       |
| Logical type equality               | Identical logical types compare equally.                                                         |
| Logical type hashing                | Equal logical types satisfy the equality and hashing contract.                                   |
| Canonical names                     | Each logical type produces its documented canonical identifier.                                  |
| Display formatting                  | Logical type Display output matches the canonical identifier.                                    |
| Classification                      | Classification methods correctly identify applicable type categories.                            |
| Concrete value identity             | Concrete values report their corresponding logical types.                                        |
| Typed NULL                          | Intended logical type information is preserved.                                                  |
| Untyped NULL                        | No intended logical type is reported.                                                            |
| NULL predicates                     | Typed NULL, untyped NULL, and concrete values are distinguished.                                 |
| NULL construction                   | Both approved NULL constructors produce their documented representations.                        |
| Primitive conversions               | Supported primitive conversions preserve logical type and payload.                               |
| Owned text conversion               | Owned text is preserved without unnecessary cloning.                                             |
| Owned binary conversion             | Owned binary data is preserved without unnecessary cloning.                                      |
| Borrowed text conversion            | Borrowed text is copied into owned storage.                                                      |
| Borrowed binary conversion          | Borrowed binary data is copied into owned storage.                                               |
| Optional conversions                | Present values remain concrete values and absent values preserve intended NULL type information. |
| Non-consuming extraction            | Matching values expose the expected payload without consuming ownership.                         |
| Mismatched non-consuming extraction | Mismatched values return `None`.                                                                 |
| NULL non-consuming extraction       | Both NULL representations return `None`.                                                         |
| Consuming extraction                | Matching values return their represented payloads.                                               |
| Owned consuming extraction          | Text and binary payloads transfer ownership without unnecessary cloning.                         |
| Type mismatch errors                | Mismatched consuming conversions return expected and actual type information.                    |
| Unexpected NULL errors              | NULL consuming conversions preserve applicable intended type information.                        |
| Integer boundaries                  | Minimum and maximum values remain representable for every supported integer type.                |
| Floating-point special values       | NaN, infinity, signed zero, and subnormal values preserve ordinary Rust behavior.                |
| Value equality                      | Structural value comparison follows documented semantics.                                        |
| Empty values                        | Empty text and binary values remain distinct from NULL.                                          |
| Diagnostic redaction                | All concrete payloads remain redacted in ordinary and alternate Debug formatting.                |
| Error diagnostics                   | Conversion errors do not expose concrete database payloads.                                      |
| Dependency constraints              | No external or internal workspace dependencies are introduced.                                   |

The implementation must comply with applicable workspace formatting, Rust, Clippy, Rustdoc, and minimum supported Rust version requirements.

### Requirements Traceability

This decision contributes to the following requirements established in PRD-0002.

| Requirement      | Contribution                                              |
| ---------------- | --------------------------------------------------------- |
| CORE-FR-002      | Backend-independent logical database type representation. |
| CORE-FR-003      | Backend-independent database value representation.        |
| CORE-FR-004      | Typed and untyped SQL NULL representation.                |
| CORE-FR-005      | Supported Rust primitive conversions.                     |
| CORE-FR-010      | Meaningful value conversion errors.                       |
| CORE-NFR-001     | Independence from other Qyra crates.                      |
| CORE-NFR-002     | Backend-independent foundational representations.         |
| CORE-NFR-003     | Zero initial external dependencies.                       |
| CORE-NFR-005–006 | Workspace Rust, Clippy, and Rustdoc compliance.           |
| CORE-NFR-007–008 | Documentation and verification coverage.                  |
| CORE-NFR-009     | Minimum supported Rust version compatibility.             |
| CORE-NFR-011     | Prohibition of unsafe code.                               |
| CORE-NFR-012     | Explicit ownership semantics.                             |
| CORE-NFR-013     | Protection against unintended sensitive value disclosure. |
| CORE-NFR-014     | Predictable and consistent public APIs.                   |
| CORE-NFR-015     | Meaningful conversion error information.                  |
| CORE-NFR-016     | Avoidance of unnecessary allocation and cloning.          |
| CORE-NFR-017     | Avoidance of premature foundational abstractions.         |

The primary acceptance criteria addressed by this decision are:

- CORE-AC-002 — Logical database type representation.
- CORE-AC-003 — Database value representation.
- CORE-AC-004 — Typed and untyped NULL behavior.
- CORE-AC-005 — Supported primitive conversions.
- CORE-AC-009 — Applicable foundational errors.
- CORE-AC-014 — Sensitive value diagnostic protection.

Extended type requirements CORE-FR-011 and CORE-FR-012 remain deferred.

Additional applicable acceptance criteria must be verified during implementation and subsequent component integration.

## Alternatives Considered

### Unified Type and Value Representation

Represent logical database types and actual values through a single generalized abstraction.

This approach reduces the number of public types but makes independent type identification, schema-related metadata, and typed NULL representation less explicit.

Separate representations provide clearer responsibility boundaries.

### Backend-Specific Type and Value Representation

Define foundational types directly according to PostgreSQL, SQLite, or MySQL type systems.

This approach provides precise backend-specific representations but violates Core's database-neutral architectural boundaries.

It also increases coupling between consuming components and individual database engines.

### Minimal Primitive Type Coverage

Support only a limited collection of Boolean, integer, floating-point, text, and binary representations.

This approach reduces initial implementation effort but may require premature numeric coercion or additional type variants during subsequent backend integration.

The selected 13-type model provides broader fixed-width numeric coverage without introducing external dependencies.

### Separate Typed and Untyped NULL Variants

Represent typed and untyped SQL NULL through separate enumeration variants.

This approach provides an explicit distinction but increases the number of variants and introduces multiple representations of the same fundamental SQL concept.

A single NULL variant containing optional type information provides a unified representation while preserving both semantics.

### Nullable Individual Value Payloads

Embed optional payloads within every concrete database value variant.

This approach associates NULL directly with individual logical types but duplicates nullability throughout the representation and complicates uniform NULL handling.

A dedicated NULL variant provides clearer separation between concrete values and SQL NULL.

### Borrowed-First or Hybrid Ownership

Represent database values through borrowed references, explicit lifetimes, or hybrid ownership abstractions.

This approach may reduce allocations for certain workloads but introduces additional lifetime complexity and public API constraints.

Owned-first representation provides a simpler initial foundation while retaining the possibility of future borrowed representations.

### Implicit Value Coercion

Allow extraction methods to perform automatic numeric widening, narrowing, textual parsing, or other conversions.

This approach may improve convenience but introduces ambiguous conversion behavior, potential data loss, and inconsistent backend expectations.

Strict extraction provides predictable and type-preserving behavior.

### Generalized Conversion Traits

Introduce custom traits for database value conversion and logical type identification.

This approach may reduce repetitive implementations and support extensibility but introduces additional foundational abstractions without established consumer requirements.

Standard-library conversion traits and explicit type-specific implementations are sufficient for the initial foundation.

### Custom Floating-Point Equality

Introduce floating-point wrappers or bitwise comparison semantics to support complete equality, hashing, and ordering.

This approach enables additional trait implementations but changes familiar floating-point semantics and introduces additional complexity.

Ordinary Rust floating-point semantics are sufficient for the initial representation.

### Unrestricted Diagnostic Formatting

Derive ordinary `Debug` implementations for database values and expose their concrete payloads.

This approach simplifies developer diagnostics but risks unintended disclosure of sensitive database values through logging and error reporting.

Manual redacted diagnostic formatting better satisfies the approved security requirements.

### Separate Backend-Independent Types and Owned Values

Provide separate logical type and owned value enumerations with fixed-width numeric representations, explicit NULL semantics, standard-library conversions, strict extraction, and redacted diagnostics.

This approach preserves database neutrality, predictable behavior, dependency minimalism, and clear architectural responsibility boundaries.

This alternative was selected.

## Consequences

### Positive

- Clear separation between logical database types and concrete values.
- Consistent foundational representations across Qyra components.
- Backend-independent logical type semantics.
- Explicit signed and unsigned numeric representations.
- Preservation of supported primitive values.
- Clear distinction between typed NULL, untyped NULL, and absent Rust values.
- Predictable owned-first value semantics.
- Allocation-free logical type identification and classification.
- Borrowing access without unnecessary cloning.
- Ownership-preserving consuming extraction.
- Standard-library conversion interoperability.
- Meaningful and type-aware conversion errors.
- Preservation of ordinary Rust floating-point semantics.
- Protection against unintended sensitive value disclosure.
- Zero initial external dependencies.
- Compatibility with future bind parameter and compiled statement representations.
- Support for incremental extended type development.
- Clear architectural boundaries for backend-specific conversion behavior.

### Negative

- Separate logical type and value enumerations require consistent maintenance.
- Additional logical types generally require corresponding value representation and conversion updates.
- Non-exhaustive enumerations require external consumers to handle unknown future variants.
- Owned text and binary values may require allocation when constructed from borrowed data.
- Cloning owned database values may incur allocation and copying costs.
- Type-specific optional conversions introduce repetitive implementation requirements.
- Strict extraction requires consumers to perform intentional type conversion when necessary.
- Ordinary floating-point equality prevents complete equality semantics for `Value`.
- Database values cannot initially be used directly as ordinary hashed collection keys.
- Redacted diagnostics provide less direct payload information during debugging.
- Canonical type identifiers must remain distinct from backend-specific SQL type names.
- Supporting a logical type does not guarantee direct compatibility with every database engine.
- Extended database types require additional architectural decisions and potentially approved dependencies.
- Deferred execution and driver integration may reveal requirements for foundational representation refinements.

## References

### Product Requirements

- [PRD-0001: Qyra](../prd/0001-qyra.md)
- [PRD-0002: Core](../prd/0002-core.md)

### Architectural Decision Records

- [ADR-0002: Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)
- [ADR-0007: Establish Core Architectural Boundaries](0007-establish-core-architectural-boundaries.md)
- [ADR-0008: Establish SQL Dialect Representation](0008-establish-sql-dialect-representation.md)

### Technical References

- [Rust Enumerations](https://doc.rust-lang.org/reference/items/enumerations.html)
- [Rust Non-Exhaustive Attribute](https://doc.rust-lang.org/reference/attributes/type_system.html#the-non_exhaustive-attribute)
- [Rust Primitive Types](https://doc.rust-lang.org/std/primitive/)
- [Rust Option](https://doc.rust-lang.org/std/option/enum.Option.html)
- [Rust String](https://doc.rust-lang.org/std/string/struct.String.html)
- [Rust Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [Rust From Trait](https://doc.rust-lang.org/std/convert/trait.From.html)
- [Rust TryFrom Trait](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)
- [Rust PartialEq Trait](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html)
- [Rust Eq Trait](https://doc.rust-lang.org/std/cmp/trait.Eq.html)
- [Rust Debug Trait](https://doc.rust-lang.org/std/fmt/trait.Debug.html)
- [Rust Display Trait](https://doc.rust-lang.org/std/fmt/trait.Display.html)
- [Rust Error Trait](https://doc.rust-lang.org/std/error/trait.Error.html)
- [PostgreSQL Data Types](https://www.postgresql.org/docs/current/datatype.html)
- [SQLite Datatypes](https://www.sqlite.org/datatype3.html)
- [MySQL Data Types](https://dev.mysql.com/doc/refman/en/data-types.html)
