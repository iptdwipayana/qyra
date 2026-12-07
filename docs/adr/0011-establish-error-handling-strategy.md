# ADR-0011: Establish Error Handling Strategy

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** core
- **Related PRDs:** [PRD-0001](../prd/0001-qyra.md), [PRD-0002](../prd/0002-core.md)
- **Related ADRs:** [ADR-0002](0002-establish-crate-dependency-boundaries.md), [ADR-0007](0007-establish-core-architectural-boundaries.md), [ADR-0008](0008-establish-sql-dialect-representation.md), [ADR-0009](0009-establish-database-type-and-value-representation.md), [ADR-0010](0010-establish-compiled-statement-and-parameter-representation.md)

## Context

Core provides shared foundational representations consumed by independently implemented components of the Qyra SQL toolkit.

Several foundational operations may fail due to unsupported input, incompatible value extraction, or invalid statement construction.

ADR-0008 establishes the dialect parsing error representation.

ADR-0009 establishes the database value conversion error representation.

ADR-0010 establishes the compiled statement construction error representation.

Although these architectural decisions establish individual error responsibilities, a consistent error handling strategy is required to govern their organization, ownership, trait implementations, propagation, source preservation, diagnostic formatting, and public API exposure.

Without a consistent strategy, foundational capabilities may introduce incompatible error conventions, unnecessary error abstractions, duplicated information, excessive allocations, and unintended disclosure of sensitive database information.

PRD-0002 requires Core to provide meaningful errors while maintaining:

- Independence from other Qyra components.
- Zero initial external dependencies.
- Explicit and predictable public APIs.
- Meaningful error information.
- Preservation of underlying error sources where applicable.
- Protection against unintended sensitive value disclosure.
- Allocation-conscious foundational representations.
- Incremental abstraction development.

An explicit error handling strategy is required to satisfy these requirements while preserving Core's architectural boundaries.

## Decision

Qyra adopts a strongly typed, capability-owned, allocation-conscious error handling strategy within `qyra-core`.

Each foundational capability owns the error types required by its fallible operations.

Errors must use standard Rust error handling conventions and manual standard-library trait implementations without introducing external error handling dependencies.

A centralized `CoreError` enumeration is not required within the initial Core Foundation.

### Error Handling Principles

| Principle             | Definition                                                                        |
| --------------------- | --------------------------------------------------------------------------------- |
| Specificity           | Errors describe concrete and meaningful failure conditions.                       |
| Ownership             | Errors belong to the capabilities responsible for producing them.                 |
| Explicitness          | Fallible operations expose intentional typed error contracts.                     |
| Composability         | Errors can be propagated or wrapped by consuming components.                      |
| Source Preservation   | Actual underlying error sources are preserved where applicable.                   |
| Security              | Diagnostic representations must not expose sensitive information unintentionally. |
| Allocation Efficiency | Structured metadata is preferred over unnecessary owned diagnostic strings.       |
| Minimalism            | Error abstractions are introduced only when justified by concrete operations.     |
| Recoverability        | Consumers can inspect applicable error conditions programmatically.               |
| Consistency           | Error naming, formatting, and behavior follow established conventions.            |
| Independence          | Core errors must not depend on higher-level component errors.                     |

Errors must not be introduced solely to maintain structural symmetry between capabilities.

### Error Ownership

The initial Core Foundation defines three capability-owned error types.

| Capability            | Public Error Type        | Responsibility                                                    |
| --------------------- | ------------------------ | ----------------------------------------------------------------- |
| Dialect               | `ParseDialectError`      | Unsupported textual dialect identifiers.                          |
| Logical database type | None                     | Initial logical type operations are infallible.                   |
| Database value        | `ValueConversionError`   | Invalid consuming value extraction.                               |
| Bind parameters       | None                     | No dedicated recoverable error conditions are required initially. |
| Compiled statement    | `CompiledStatementError` | Invalid foundational statement representations.                   |

The error ownership model must preserve the architectural boundaries established in ADR-0007.

A capability must not define errors for operations belonging to another capability or component.

The following error types are excluded from the initial foundation:

- `CoreError`.
- `DataTypeError`.
- `ParametersError`.
- Generalized database execution errors.
- Generalized database connection errors.
- Generalized backend protocol errors.

Additional error types must be introduced only when corresponding operations establish meaningful recoverable failure conditions.

### Error Organization

Error types must initially reside alongside the capabilities responsible for producing them.

| Error Type               | Source File                         | Module      |
| ------------------------ | ----------------------------------- | ----------- |
| `ParseDialectError`      | `crates/qyra-core/src/dialect.rs`   | `dialect`   |
| `ValueConversionError`   | `crates/qyra-core/src/value.rs`     | `value`     |
| `CompiledStatementError` | `crates/qyra-core/src/statement.rs` | `statement` |

The initial source organization remains:

```text
crates/qyra-core/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── dialect.rs
    ├── datatype.rs
    ├── value.rs
    ├── parameter.rs
    └── statement.rs
```

A centralized `error.rs` module or `error/` directory must not be introduced within the initial foundation.

Capability-specific error submodules may be introduced when concrete implementation complexity justifies them.

Such internal restructuring must preserve established public access paths where practical.

A separate shared error crate and a custom foundational error trait are not required.

### Error Naming Conventions

Public error types should use PascalCase identifiers ending in `Error`.

The following naming patterns are established as guidelines.

| Error Category                 | Naming Pattern          | Example                  |
| ------------------------------ | ----------------------- | ------------------------ |
| Parsing                        | `Parse{Type}Error`      | `ParseDialectError`      |
| Conversion                     | `{Type}ConversionError` | `ValueConversionError`   |
| Construction                   | `{Type}Error`           | `CompiledStatementError` |
| Future execution operations    | Capability-specific     | Deferred.                |
| Future connectivity operations | Capability-specific     | Deferred.                |

Error variant names must describe meaningful failure conditions rather than generic operation failures.

Associated field names must communicate the semantic meaning of stored error information.

Exact filenames, modules, public error names, variants, associated fields, methods, and diagnostic messages must be reviewed and approved before their implementation.

### Dialect Parsing Error

The dialect capability defines a public error type named `ParseDialectError`.

This error represents unsupported textual SQL dialect identifiers.

#### Representation

| Property                  | Approved Specification |
| ------------------------- | ---------------------- |
| Public Type               | `ParseDialectError`    |
| Representation            | Public unit struct     |
| Source File               | `dialect.rs`           |
| Module                    | `dialect`              |
| Associated Fields         | None                   |
| Non-Exhaustive Attribute  | Not applied            |
| Stored Input              | None                   |
| Stored Error Source       | None                   |
| Heap-Allocated Error Data | None                   |

The error must not retain the original parsing input.

Unsupported input may contain sensitive information, including database connection URLs, credentials, or arbitrary user-provided data.

The unit struct representation is sufficient because the initial parsing operation exposes a single failure category.

Changing the unit struct representation in a future release may introduce public API compatibility concerns and must therefore be reviewed.

#### Failure Conditions

The dialect parser must return `ParseDialectError` for:

- Unsupported dialect identifiers.
- Unsupported aliases.
- Empty input.
- Whitespace-only input.
- Other input that does not match an approved dialect identifier.

Parsing behavior remains governed by ADR-0008.

#### Diagnostic Message

The approved `Display` message is:

`unsupported SQL dialect`

The message must not include the original input.

#### Inherent Methods

No additional inherent methods are required.

The unit struct representation and standard-library error trait implementations provide sufficient functionality.

### Database Value Conversion Error

The database value capability defines a public error enumeration named `ValueConversionError`.

This error represents failures arising from strict consuming extraction of database values into supported Rust types.

#### Representation

| Property                  | Approved Specification   |
| ------------------------- | ------------------------ |
| Public Type               | `ValueConversionError`   |
| Representation            | Enumeration              |
| Source File               | `value.rs`               |
| Module                    | `value`                  |
| Extensibility             | Non-exhaustive           |
| Stored Metadata           | Logical type information |
| Stored Concrete Value     | None                     |
| Stored Error Source       | None                     |
| Heap-Allocated Error Data | None                     |

The enumeration must use the `#[non_exhaustive]` attribute.

Individual variants remain exhaustive initially.

Their associated field structures form part of the intentional public API.

The approved variants are:

- `TypeMismatch`.
- `UnexpectedNull`.

#### TypeMismatch

The `TypeMismatch` variant represents an extraction request whose expected logical type differs from the logical type of a concrete database value.

The approved associated fields are:

| Field      | Type       | Responsibility                                  |
| ---------- | ---------- | ----------------------------------------------- |
| `expected` | `DataType` | Logical type requested by the consumer.         |
| `actual`   | `DataType` | Logical type represented by the concrete value. |

The variant must preserve the expected and actual logical type identities.

It must not retain the original database value.

The approved `Display` message template is:

`expected {expected}, found {actual}`

The placeholders must be formatted using the canonical `DataType` display representation established in ADR-0009.

Illustrative messages include:

- `expected int32, found text`
- `expected int64, found uint64`
- `expected boolean, found binary`

The error must not expose the actual concrete payload.

#### UnexpectedNull

The `UnexpectedNull` variant represents an attempt to extract SQL NULL into a non-nullable Rust target type.

The approved associated fields are:

| Field       | Type               | Responsibility                                         |
| ----------- | ------------------ | ------------------------------------------------------ |
| `expected`  | `DataType`         | Logical type requested by the consumer.                |
| `null_type` | `Option<DataType>` | Intended logical type information carried by SQL NULL. |

The `null_type` field must preserve the distinction between typed and untyped SQL NULL.

A typed NULL must preserve its intended logical type even when that type differs from the requested logical type.

The approved message template for typed NULL is:

`expected {expected}, found SQL NULL (intended type: {null_type})`

The approved message template for untyped NULL is:

`expected {expected}, found untyped SQL NULL`

Illustrative messages include:

- `expected int32, found SQL NULL (intended type: int32)`
- `expected int32, found SQL NULL (intended type: text)`
- `expected text, found untyped SQL NULL`

The intended NULL type must use the canonical `DataType` display representation.

#### Error Classification

Strict consuming extraction must distinguish concrete type mismatches from SQL NULL.

| Represented Value     | Requested Logical Type | Outcome                |
| --------------------- | ---------------------- | ---------------------- |
| Concrete `Int32`      | `Int32`                | Successful extraction. |
| Concrete `Int32`      | `Int64`                | `TypeMismatch`.        |
| Concrete `Text`       | `Int32`                | `TypeMismatch`.        |
| NULL typed as `Int32` | `Int32`                | `UnexpectedNull`.      |
| NULL typed as `Text`  | `Int32`                | `UnexpectedNull`.      |
| Untyped NULL          | `Int32`                | `UnexpectedNull`.      |

Every SQL NULL extraction failure into a non-nullable target must produce `UnexpectedNull`.

NULL extraction failures must not be classified as ordinary concrete type mismatches.

Non-consuming `Value` accessors continue to return `None` for mismatched variants and SQL NULL, following ADR-0009.

#### Inherent Methods

No additional inherent error methods are required.

Consumers inspect the approved variants and associated fields through pattern matching.

The following convenience methods remain deferred:

- `expected`.
- `actual`.
- `is_type_mismatch`.
- `is_unexpected_null`.

Additional error constructors and metadata accessors may be considered when concrete consumer requirements justify them.

#### Excluded Error Conditions

The initial error representation must not contain variants for:

- Numeric overflow.
- Numeric underflow.
- Arbitrary value casting.
- Textual value parsing.
- Backend-specific type incompatibility.
- Wire protocol encoding.
- Database execution failures.

Such errors belong to the operations and components responsible for producing them.

### Compiled Statement Construction Error

The compiled statement capability defines a public error enumeration named `CompiledStatementError`.

This error represents failures arising from foundational statement representation validation.

#### Representation

| Property                  | Approved Specification   |
| ------------------------- | ------------------------ |
| Public Type               | `CompiledStatementError` |
| Representation            | Enumeration              |
| Source File               | `statement.rs`           |
| Module                    | `statement`              |
| Extensibility             | Non-exhaustive           |
| Variant Representation    | Unit variants            |
| Stored SQL Text           | None                     |
| Stored Parameters         | None                     |
| Stored Error Source       | None                     |
| Heap-Allocated Error Data | None                     |

The enumeration must use the `#[non_exhaustive]` attribute.

The approved variants are:

- `EmptySql`.
- `ContainsNul`.

#### EmptySql

The `EmptySql` variant represents SQL text that is empty or contains only whitespace.

The approved `Display` message is:

`SQL text must not be empty`

Public documentation must explicitly state that this error includes whitespace-only SQL text.

Whitespace validation must follow the approved construction contract established in ADR-0010.

#### ContainsNul

The `ContainsNul` variant represents SQL text containing a NUL character.

The approved `Display` message is:

`SQL text must not contain NUL characters`

The error must not retain or disclose the original SQL text.

#### Inherent Methods

No additional inherent methods are required.

Consumers may inspect the approved error variants through pattern matching.

#### Excluded Error Conditions

The compiled statement construction error must not contain variants for:

- Invalid SQL grammar.
- SQL placeholder mismatch.
- Backend parameter count limits.
- Unsupported backend SQL features.
- Backend dialect incompatibility.
- Parameter encoding failures.
- Statement preparation failures.
- Statement execution failures.

The representation validation boundary remains governed by ADR-0010.

Successful statement construction does not guarantee SQL validity, placeholder correspondence, backend compatibility, or successful execution.

### Standard-Library Trait Implementations

All three initial public error types must derive the following standard-library traits.

| Trait       | Responsibility                                   |
| ----------- | ------------------------------------------------ |
| `Debug`     | Provide developer-facing diagnostic information. |
| `Clone`     | Support explicit error duplication.              |
| `Copy`      | Provide lightweight error value semantics.       |
| `PartialEq` | Support structural error comparison.             |
| `Eq`        | Establish complete error equality semantics.     |

All three error types must manually implement the following traits.

| Trait               | Responsibility                                             |
| ------------------- | ---------------------------------------------------------- |
| `std::fmt::Display` | Provide meaningful human-readable diagnostics.             |
| `std::error::Error` | Support standard Rust error handling and interoperability. |

The following trait implementations are excluded initially.

| Trait        | Reason                                                          |
| ------------ | --------------------------------------------------------------- |
| `Hash`       | No concrete hashed collection requirement has been established. |
| `Default`    | Errors must represent actual failure conditions.                |
| `PartialOrd` | Error conditions have no required natural ordering.             |
| `Ord`        | No total ordering of error conditions is required.              |

Additional trait implementations require concrete consumer justification.

### Thread Safety and Lifetime Requirements

All three initial error types must satisfy:

- `Send`.
- `Sync`.
- `'static`.

These properties must arise naturally from their representations.

Unsafe implementations of thread-safety traits must not be introduced.

The initial error representations contain no borrowed input, runtime handles, thread-local state, or externally owned resources.

These requirements support future interoperability with asynchronous execution and thread-safe error propagation without introducing mandatory runtime dependencies.

Additional error bounds required by execution contracts remain deferred until M04.

### Error Equality Semantics

Error equality must follow ordinary structural Rust equality.

`ParseDialectError` instances compare equally because the error has a single unit representation.

`ValueConversionError` instances compare equally when their variants and corresponding logical type metadata compare equally.

`CompiledStatementError` instances compare equally when they represent the same error variant.

Error equality must not depend on formatted diagnostic strings.

The conversion error can implement `Eq` even though `Value` cannot, because the error stores only logical type metadata rather than actual floating-point values.

### Error Propagation

Fallible foundational operations must return their concrete associated error types.

| Operation                           | Return Contract                                     |
| ----------------------------------- | --------------------------------------------------- |
| Dialect string parsing              | `Result<Dialect, ParseDialectError>`                |
| Consuming database value extraction | `Result<T, ValueConversionError>`                   |
| Compiled statement construction     | `Result<CompiledStatement, CompiledStatementError>` |

The return contract must reflect the semantics of the operation.

- Infallible operations should return their values directly.
- Operations where absence is an expected outcome should use `Option` where appropriate.
- Operations with meaningful recoverable failures should use typed `Result` values.

Fallible operations must not erase their concrete error types without a justified abstraction boundary.

Infallible operations must not introduce unnecessary `Result` wrappers solely for consistency.

#### Cross-Component Propagation

Consuming Qyra components may:

- Return a Core error directly.
- Wrap a Core error within their own contextual error representation.
- Implement explicit `From` conversions where appropriate.
- Propagate compatible errors using the standard `?` operator.
- Recover from specific error conditions.

```mermaid
flowchart TD
    OP[Core Fallible Operation]
    ERROR[Concrete Core Error]
    CONSUMER[Consuming Component]
    HANDLE[Handle Error]
    PROPAGATE[Propagate Core Error]
    WRAP[Wrap With Component Context]

    OP --> ERROR
    ERROR --> CONSUMER
    CONSUMER --> HANDLE
    CONSUMER --> PROPAGATE
    CONSUMER --> WRAP
```

The consuming component owns its contextual error representation and corresponding error conversion implementations.

Core must not depend on higher-level component error types.

#### Error Conversion Policy

Explicit error conversions must represent meaningful propagation or wrapping relationships.

Conversions between unrelated foundational errors must not be introduced.

The following conversions are excluded:

- `ParseDialectError` into `ValueConversionError`.
- `ValueConversionError` into `CompiledStatementError`.
- `CompiledStatementError` into `ParseDialectError`.
- Other arbitrary conversions between unrelated foundational error conditions.

Structured errors should not be converted into formatted strings solely for propagation.

Such conversions discard programmatically accessible error information and may prevent appropriate source preservation.

#### Error Aggregation and Type Erasure

The following abstractions are not required within M02:

- A centralized `CoreError` enumeration.
- A global `CoreResult<T>` alias.
- A common custom error trait.
- Mandatory boxed error representations.

Boxed error representations and type-specific `Result` aliases remain deferred until concrete consumer requirements justify them.

Future execution contracts may establish additional shared error abstractions through reviewed architectural decisions.

### Error Source Preservation

Core error types must preserve actual underlying error causes where applicable.

The initial M02 error representations originate directly from their respective operations and do not wrap underlying errors.

| Error Type               | Underlying Error Source |
| ------------------------ | ----------------------- |
| `ParseDialectError`      | None                    |
| `ValueConversionError`   | None                    |
| `CompiledStatementError` | None                    |

The initial error implementations should use the default `std::error::Error::source` behavior.

No explicit `source` override is required for these representations.

#### Future Source Handling

Future errors that wrap underlying failures must:

- Preserve the underlying error when appropriate.
- Provide meaningful contextual information.
- Expose the underlying cause through `Error::source` where applicable.
- Avoid replacing structured errors with formatted strings.
- Avoid unnecessarily duplicating the underlying error message in the outer diagnostic.

Source preservation must be evaluated together with sensitive diagnostic requirements.

An underlying external or backend error may itself contain sensitive information.

Redacting an outer error does not automatically redact the underlying source or subsequent error chain.

Future error designs must establish appropriate source-exposure, diagnostic, and logging contracts before wrapping potentially sensitive backend errors.

These execution-related contracts remain deferred until the corresponding requirements become concrete.

### Recoverable Failure and Panic Policy

Ordinary input validation and expected conversion failures must be handled through their approved return contracts.

| Failure Condition                     | Required Behavior                              |
| ------------------------------------- | ---------------------------------------------- |
| Unsupported dialect identifier        | Return `ParseDialectError`.                    |
| Concrete value type mismatch          | Return `ValueConversionError::TypeMismatch`.   |
| Unexpected SQL NULL                   | Return `ValueConversionError::UnexpectedNull`. |
| Invalid parameter index through `get` | Return `None`.                                 |
| Empty or whitespace-only SQL          | Return `CompiledStatementError::EmptySql`.     |
| SQL containing NUL                    | Return `CompiledStatementError::ContainsNul`.  |

Public Core APIs must not intentionally panic for ordinary validation failures, unsupported input, or type mismatches.

Production implementations should avoid unnecessary use of:

- `unwrap`.
- `expect`.
- Explicit `panic` invocations.

Internal invariant violations must be evaluated according to their concrete implementation requirements.

This policy does not guarantee the absence of every possible panic or allocation failure.

Standard-library collection operations retain their documented capacity, allocation, and panic behavior.

Applicable panic conditions must be documented when required.

### Display Formatting Conventions

Human-readable error messages must be concise, meaningful, and consistent.

The following formatting conventions apply:

- Begin messages with lowercase wording unless the first term is an acronym or proper name.
- Avoid unnecessary trailing punctuation.
- Describe the actual failure condition.
- Avoid unnecessarily repeating the operation that produced the error.
- Use canonical logical type identifiers where applicable.
- Avoid exposing arbitrary input, SQL text, or concrete database values.
- Keep diagnostic wording independent of programmatic error classification.

The approved message registry is:

| Error Condition         | Display Message                                                    |
| ----------------------- | ------------------------------------------------------------------ |
| Dialect parsing failure | `unsupported SQL dialect`                                          |
| Concrete type mismatch  | `expected {expected}, found {actual}`                              |
| Unexpected typed NULL   | `expected {expected}, found SQL NULL (intended type: {null_type})` |
| Unexpected untyped NULL | `expected {expected}, found untyped SQL NULL`                      |
| Empty SQL               | `SQL text must not be empty`                                       |
| Embedded NUL            | `SQL text must not contain NUL characters`                         |

These messages are approved for the initial implementation.

Changes to the approved wording require review.

Consumers must not parse diagnostic messages to determine programmatic error conditions.

Programmatic error handling must use the corresponding concrete error types, variants, and associated fields.

### Error Debug Formatting

The initial error representations must derive `Debug`.

Their stored information contains only error identities and approved logical type metadata.

Illustrative ordinary `Debug` representations include:

```text
ParseDialectError

TypeMismatch { expected: Int32, actual: Text }

UnexpectedNull { expected: Int32, null_type: Some(Text) }

UnexpectedNull { expected: Int32, null_type: None }

EmptySql

ContainsNul
```

Both ordinary and alternate `Debug` formatting must avoid sensitive information disclosure.

If a future error representation introduces fields containing potentially sensitive data, its diagnostic implementation must be reevaluated before those fields are introduced.

Derived diagnostic formatting must not be retained when it violates the approved disclosure policy.

### Sensitive Diagnostic Policy

Core must prevent unintended disclosure of sensitive database information through default diagnostic formatting.

This policy applies to foundational representations and their associated errors.

| Representation           | Permitted Diagnostic Information                         | Prohibited Diagnostic Information                                         |
| ------------------------ | -------------------------------------------------------- | ------------------------------------------------------------------------- |
| `Dialect`                | Dialect identity.                                        | Unrelated backend or connection information.                              |
| `DataType`               | Logical type identity.                                   | Concrete database values.                                                 |
| `Value`                  | Variant identity and NULL metadata.                      | Concrete value payloads.                                                  |
| `Parameters`             | Parameter count.                                         | Individual values, logical types, and NULL metadata.                      |
| `CompiledStatement`      | Dialect identity and parameter count.                    | SQL text, SQL length, concrete values, and individual parameter metadata. |
| `ParseDialectError`      | Error identity.                                          | Original parsing input.                                                   |
| `ValueConversionError`   | Expected, actual, and intended logical type information. | Concrete database values.                                                 |
| `CompiledStatementError` | Error identity.                                          | Original SQL text and associated parameters.                              |

These restrictions apply to both ordinary and alternate `Debug` formatting.

The approved redaction marker is:

`<redacted>`

Redaction must not modify, normalize, or otherwise alter the original stored data.

Consumers requiring access to actual SQL or database values must use the corresponding intentional inspection and extraction APIs.

Once data has been explicitly extracted, the consuming component remains responsible for protecting it.

### Approved Foundational Diagnostic Formatting

This decision finalizes the outstanding diagnostic formatting conventions established in ADR-0009 and ADR-0010.

#### Database Value Diagnostics

The `Value` representation must implement `Debug` manually.

All concrete value payloads must be replaced with the approved redaction marker.

The approved ordinary diagnostic format for concrete values consists of the variant name followed by the redaction marker enclosed in parentheses.

| Value Variant | Diagnostic Output     |
| ------------- | --------------------- |
| `Boolean`     | `Boolean(<redacted>)` |
| `Int8`        | `Int8(<redacted>)`    |
| `Int16`       | `Int16(<redacted>)`   |
| `Int32`       | `Int32(<redacted>)`   |
| `Int64`       | `Int64(<redacted>)`   |
| `UInt8`       | `UInt8(<redacted>)`   |
| `UInt16`      | `UInt16(<redacted>)`  |
| `UInt32`      | `UInt32(<redacted>)`  |
| `UInt64`      | `UInt64(<redacted>)`  |
| `Float32`     | `Float32(<redacted>)` |
| `Float64`     | `Float64(<redacted>)` |
| `Text`        | `Text(<redacted>)`    |
| `Binary`      | `Binary(<redacted>)`  |

SQL NULL diagnostics may preserve intended logical type metadata.

| NULL Representation   | Diagnostic Output   |
| --------------------- | ------------------- |
| Untyped NULL          | `Null(None)`        |
| NULL typed as `Int32` | `Null(Some(Int32))` |
| NULL typed as `Text`  | `Null(Some(Text))`  |

Typed NULL formatting uses the logical type variant identity rather than its canonical lowercase display identifier.

The redaction marker must appear without surrounding quotation marks.

The diagnostic representation must not expose:

- Boolean payloads.
- Integer payloads.
- Floating-point payloads.
- Text contents.
- Text lengths.
- Binary contents.
- Binary lengths.

#### Parameter Collection Diagnostics

The `Parameters` representation must implement `Debug` manually.

The approved diagnostic count field is `len`.

The approved ordinary diagnostic format is:

`Parameters { len: 3 }`

The numeric value must reflect the actual number of stored bind parameters.

An empty collection must produce:

`Parameters { len: 0 }`

The diagnostic representation must not expose individual parameter values, logical types, NULL metadata, storage capacity, or allocation details.

#### Compiled Statement Diagnostics

The `CompiledStatement` representation must implement `Debug` manually.

The approved ordinary diagnostic format is:

`CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 3 }`

The approved diagnostic field names and order are:

| Position | Field             | Diagnostic Behavior                          |
| -------- | ----------------- | -------------------------------------------- |
| 0        | `dialect`         | Expose target dialect variant identity.      |
| 1        | `sql`             | Expose only the approved redaction marker.   |
| 2        | `parameter_count` | Expose the number of stored bind parameters. |

The SQL redaction marker must appear without surrounding quotation marks.

The dialect identity must use its diagnostic variant representation, consistent with ADR-0008.

Parameterless compiled statements must report a parameter count of zero.

The diagnostic representation must not expose original SQL text, SQL length, individual parameter types, NULL metadata, or concrete parameter payloads.

#### Alternate Diagnostic Formatting

Alternate `Debug` formatting may change whitespace and indentation.

For example:

```text
CompiledStatement {
    dialect: Postgres,
    sql: <redacted>,
    parameter_count: 3,
}
```

Alternate formatting must preserve the same approved field names, semantic information, and disclosure restrictions.

It must not provide additional access to redacted data.

#### Display Exclusions

The following foundational representations must not implement `Display` within M02:

- `Value`.
- `Parameters`.
- `CompiledStatement`.

This avoids accidental payload disclosure and prevents diagnostic formatting from being mistaken for SQL literal construction or executable SQL generation.

`Dialect`, `DataType`, and the approved foundational errors retain their intentional `Display` implementations.

### Public API Exposure

The initial error types must provide explicit crate-root re-exports alongside intentional module-level access.

The approved public access paths are:

| Public Error             | Access Path                                    |
| ------------------------ | ---------------------------------------------- |
| `ParseDialectError`      | `qyra_core::ParseDialectError`                 |
| `ParseDialectError`      | `qyra_core::dialect::ParseDialectError`        |
| `ValueConversionError`   | `qyra_core::ValueConversionError`              |
| `ValueConversionError`   | `qyra_core::value::ValueConversionError`       |
| `CompiledStatementError` | `qyra_core::CompiledStatementError`            |
| `CompiledStatementError` | `qyra_core::statement::CompiledStatementError` |

Crate-root re-exports must be explicit.

Wildcard re-exports must not be introduced.

No separate public error module or error prelude is required.

Internal error construction helpers and diagnostic formatting helpers remain private unless approved consumer requirements justify broader visibility.

### Architectural Responsibility Boundaries

| Responsibility                               | Owning Component                 |
| -------------------------------------------- | -------------------------------- |
| Dialect parsing errors                       | Core dialect capability.         |
| Strict value extraction errors               | Core value capability.           |
| Foundational statement validation errors     | Core statement capability.       |
| SQL AST construction errors                  | `qyra-incant`.                   |
| SQL compilation errors                       | `qyra-incant`.                   |
| Identifier and placeholder generation errors | `qyra-incant`.                   |
| Entity mapping and persistence errors        | `qyra-bind`.                     |
| Migration lifecycle errors                   | `qyra-epoch`.                    |
| Backend connection errors                    | Database drivers.                |
| Backend protocol errors                      | Database drivers.                |
| Backend encoding and decoding errors         | Database drivers.                |
| Backend execution errors                     | Database drivers.                |
| Shared execution error contracts             | Future Core execution layer.     |
| CLI configuration and command errors         | `qyra-cli`.                      |
| Component orchestration errors               | Responsible orchestration layer. |

Core must not introduce backend-specific error information into foundational errors.

Higher-level components remain responsible for establishing their own contextual error representations.

### Dependency Constraints

The initial Core error handling strategy must:

- Depend only on the Rust standard library and approved Core representations.
- Introduce no external dependencies.
- Introduce no dependencies on other Qyra crates.
- Introduce no mandatory asynchronous runtime dependencies.
- Contain no unsafe code.

The following external error handling dependencies are excluded from the initial foundation:

- `thiserror`.
- `anyhow`.
- Other generalized error handling libraries.

Any future dependency proposal must follow the admission policy established in ADR-0007.

### Documentation Requirements

Each capability owning an error type must include concise documentation describing:

- The responsibility of the error type.
- Supported error conditions.
- Error variant semantics.
- Associated field meanings.
- Applicable operation return contracts.
- Diagnostic behavior.
- Underlying source behavior.
- Sensitive information disclosure restrictions.
- Extensibility considerations.

Fallible public methods and functions must document their error conditions where applicable.

Applicable public API documentation should include an `# Errors` section.

Potential panic conditions must be documented through an appropriate `# Panics` section where applicable.

Usage examples should demonstrate:

- Handling an unsupported dialect identifier.
- Handling a concrete database value type mismatch.
- Handling typed and untyped SQL NULL extraction failures.
- Handling empty SQL construction.
- Handling SQL containing NUL characters.
- Inspecting structured error information.
- Propagating concrete error types.
- Formatting errors without exposing sensitive input.

Executable documentation examples must be provided whenever practical.

### Verification Requirements

Error verification must remain associated with the capabilities responsible for producing the errors.

A centralized error test module is not required within the initial foundation.

#### General Error Verification

| Verification                    | Expected Behavior                                                      |
| ------------------------------- | ---------------------------------------------------------------------- |
| Standard error interoperability | All three public error types implement `std::error::Error`.            |
| Debug support                   | All error types provide developer-facing diagnostics.                  |
| Display support                 | All error types provide the approved human-readable messages.          |
| Thread safety                   | All error types satisfy `Send` and `Sync`.                             |
| Lifetime compatibility          | All error types satisfy `'static`.                                     |
| Clone semantics                 | Cloning preserves error identity and metadata.                         |
| Copy semantics                  | Copying preserves error identity and metadata.                         |
| Equality semantics              | Equivalent error representations compare equally.                      |
| Source behavior                 | All initial error types return `None` from `Error::source`.            |
| Diagnostic security             | Error formatting does not disclose sensitive input or concrete values. |
| Dependency constraints          | No external or internal workspace dependencies are introduced.         |

#### Dialect Error Verification

| Verification              | Expected Behavior                                 |
| ------------------------- | ------------------------------------------------- |
| Unsupported identifier    | Produces `ParseDialectError`.                     |
| Unsupported alias         | Produces `ParseDialectError`.                     |
| Empty input               | Produces `ParseDialectError`.                     |
| Whitespace-only input     | Produces `ParseDialectError`.                     |
| Display formatting        | Produces `unsupported SQL dialect`.               |
| Debug formatting          | Exposes only the error identity.                  |
| Sensitive input rejection | Original input is neither retained nor disclosed. |

#### Value Conversion Error Verification

| Verification               | Expected Behavior                                                     |
| -------------------------- | --------------------------------------------------------------------- |
| Concrete type mismatch     | Produces `TypeMismatch`.                                              |
| Expected type preservation | Preserves the requested logical type.                                 |
| Actual type preservation   | Preserves the represented concrete logical type.                      |
| Typed NULL extraction      | Produces `UnexpectedNull` with intended type metadata.                |
| Untyped NULL extraction    | Produces `UnexpectedNull` without intended type metadata.             |
| Mismatched typed NULL      | Produces `UnexpectedNull`, not `TypeMismatch`.                        |
| Matching typed NULL        | Produces `UnexpectedNull` when extracting into a non-nullable target. |
| Type mismatch formatting   | Uses approved canonical logical type names and message template.      |
| Typed NULL formatting      | Uses the approved typed NULL message template.                        |
| Untyped NULL formatting    | Uses the approved untyped NULL message template.                      |
| Sensitive value protection | Errors do not retain or disclose concrete database payloads.          |

#### Compiled Statement Error Verification

| Verification                   | Expected Behavior                                       |
| ------------------------------ | ------------------------------------------------------- |
| Empty SQL rejection            | Produces `EmptySql`.                                    |
| Whitespace-only SQL rejection  | Produces `EmptySql`.                                    |
| Embedded NUL rejection         | Produces `ContainsNul`.                                 |
| Empty SQL formatting           | Produces `SQL text must not be empty`.                  |
| NUL error formatting           | Produces `SQL text must not contain NUL characters`.    |
| Sensitive SQL protection       | Errors do not retain or disclose original SQL text.     |
| Sensitive parameter protection | Errors do not retain or disclose associated parameters. |

#### Foundational Diagnostic Verification

| Verification                 | Expected Behavior                                                                 |
| ---------------------------- | --------------------------------------------------------------------------------- |
| Boolean diagnostics          | Concrete payload is redacted.                                                     |
| Signed integer diagnostics   | Every supported signed integer payload is redacted.                               |
| Unsigned integer diagnostics | Every supported unsigned integer payload is redacted.                             |
| Floating-point diagnostics   | Every supported floating-point payload is redacted.                               |
| Text diagnostics             | Text contents and lengths are not disclosed.                                      |
| Binary diagnostics           | Binary contents and lengths are not disclosed.                                    |
| Typed NULL diagnostics       | Intended logical type identity is preserved.                                      |
| Untyped NULL diagnostics     | Untyped NULL remains distinguishable.                                             |
| Parameter diagnostics        | Only the approved `len` field is exposed.                                         |
| Empty parameter diagnostics  | The count is zero.                                                                |
| Statement diagnostics        | Dialect, redaction marker, and parameter count are exposed in the approved order. |
| SQL redaction                | SQL text and SQL length are not disclosed.                                        |
| Exact ordinary formatting    | Output matches the approved diagnostic conventions.                               |
| Alternate formatting         | No additional sensitive information is exposed.                                   |
| Data preservation            | Formatting does not modify stored SQL or values.                                  |

Verification must include applicable unit tests and documentation tests.

All implementations must comply with workspace formatting, Rust, Clippy, Rustdoc, and minimum supported Rust version requirements.

### Requirements Traceability

This decision contributes to the following requirements established in PRD-0002.

| Requirement      | Contribution                                              |
| ---------------- | --------------------------------------------------------- |
| CORE-FR-010      | Meaningful errors for fallible foundational operations.   |
| CORE-NFR-001     | Independent capability-owned error representations.       |
| CORE-NFR-002     | Backend-independent error contracts.                      |
| CORE-NFR-003     | Zero initial external dependencies.                       |
| CORE-NFR-004     | Runtime-neutral error representations.                    |
| CORE-NFR-005–006 | Workspace Rust, Clippy, and Rustdoc compliance.           |
| CORE-NFR-007–008 | Documented and independently verified error contracts.    |
| CORE-NFR-009     | Minimum supported Rust version compatibility.             |
| CORE-NFR-011     | Prohibition of unsafe code.                               |
| CORE-NFR-012     | Explicit ownership and lifetime semantics.                |
| CORE-NFR-013     | Protection against unintended sensitive value disclosure. |
| CORE-NFR-014     | Predictable and consistent public error APIs.             |
| CORE-NFR-015     | Meaningful error information and source preservation.     |
| CORE-NFR-016     | Allocation-conscious error representations.               |
| CORE-NFR-017     | Avoidance of speculative error abstractions.              |

The primary acceptance criteria addressed by this decision are:

- CORE-AC-009 — Applicable fallible operations expose documented error conditions.
- CORE-AC-014 — Default diagnostics do not unintentionally expose sensitive parameter data.

Additional applicable acceptance criteria must be verified during implementation and subsequent component integration.

### Decision Scope

This decision establishes the initial foundational error handling strategy and finalizes the approved M02 error representations and diagnostic conventions.

The following responsibilities remain deferred:

- Shared asynchronous execution error contracts.
- Connection lifecycle errors.
- Transaction lifecycle errors.
- Database preparation errors.
- Backend error classification.
- Backend-specific error metadata.
- SQLSTATE representation.
- Error retryability classification.
- Connection failure recovery contracts.
- Error handling for connection pooling.
- External error source sanitization and exposure strategies.

These responsibilities must be evaluated during M04 and subsequent component development.

The initial error strategy must not introduce speculative execution-related abstractions.

## Alternatives Considered

### Centralized CoreError Enumeration

Define one centralized error enumeration representing every failure condition within Core.

This approach simplifies common return types but couples unrelated capabilities and requires consumers to handle errors that may be impossible for a particular operation.

It also risks turning a foundational error enumeration into an unrestricted aggregation of unrelated failures.

Capability-owned errors provide more precise operation-level contracts.

### Hybrid Error Aggregation

Define individual capability-owned errors and wrap them within a shared Core error enumeration.

This approach preserves specific error types while supporting common propagation boundaries.

However, no current M02 operation requires such aggregation.

Introducing both representations would create additional conversions, maintenance obligations, and public abstractions without concrete justification.

### Centralized Error Module

Place all foundational error types within a dedicated `error.rs` module or `error/` directory.

This approach provides a single location for error definitions but separates errors from the operations responsible for producing them.

The current number and complexity of foundational errors do not justify centralized organization.

Colocating errors provides clearer ownership and follows the approved incremental capability-based architecture.

### External Error Handling Libraries

Use external error handling libraries to derive implementations or provide generalized error propagation.

This approach can reduce implementation boilerplate and simplify certain contextual error operations.

However, the initial error representations are sufficiently simple to implement using standard Rust traits.

External dependencies are unnecessary for the approved M02 requirements.

### Boxed Error Representations

Return boxed standard-library error trait objects from foundational operations.

This approach provides flexible error propagation across heterogeneous operations but introduces type erasure and may require heap allocation.

It also makes operation-specific failure conditions less explicit.

Concrete typed errors provide more appropriate contracts for the initial foundation.

### String-Based Error Representation

Represent failures using owned or borrowed diagnostic strings.

This approach simplifies textual error construction but loses structured error identity and programmatically accessible metadata.

It may also introduce unnecessary allocations and sensitive data disclosure.

Strongly typed error representations provide clearer and more predictable semantics.

### Payload-Retaining Errors

Retain original parsing input, concrete database values, SQL text, or associated parameters within error representations.

This approach provides additional diagnostic information but increases memory retention and introduces sensitive information disclosure risks.

The initial error conditions can be described adequately using error identity and logical type metadata.

### Unrestricted Diagnostic Formatting

Expose concrete foundational values and SQL text through ordinary diagnostic formatting.

This approach provides more detailed debugging information but risks unintended disclosure through logs, error reporting, and diagnostic output.

Approved redaction policies provide safer default diagnostic behavior.

### Capability-Owned Standard-Library Errors

Define dedicated errors within their producing capabilities.

Use concrete typed return contracts, structured metadata, manual standard-library trait implementations, explicit propagation, appropriate source preservation, and approved diagnostic redaction.

This approach satisfies the current foundational requirements without introducing unnecessary dependencies, allocations, or premature abstractions.

This alternative was selected.

## Consequences

### Positive

- Clear ownership of foundational error conditions.
- Precise operation-specific error contracts.
- Consistent error naming and organization.
- Independent capability development.
- Meaningful structured error information.
- Predictable error equality semantics.
- Lightweight copyable initial error representations.
- Standard-library error interoperability.
- Compatibility with future thread-safe and asynchronous error handling.
- Explicit error propagation boundaries.
- Preservation of actual underlying error sources where applicable.
- Consistent diagnostic message conventions.
- Protection against unintended sensitive input disclosure.
- Protection against unintended concrete database value disclosure.
- Protection against unintended SQL text disclosure.
- Allocation-conscious error representations.
- Zero initial external dependencies.
- Clear distinction between foundational and execution-related errors.
- Consistency with approved Core architectural boundaries.
- Improved independent testability and requirements traceability.

### Negative

- Manual trait implementations introduce additional implementation boilerplate.
- Consumers may need to wrap multiple capability-specific errors within their own contextual representations.
- No centralized foundational error type is available initially.
- Non-exhaustive error enumerations require downstream fallback handling.
- Public error variant field structures introduce API compatibility obligations.
- The ordinary public unit struct representation of `ParseDialectError` limits compatible structural expansion.
- Errors intentionally retain less diagnostic information than payload-retaining alternatives.
- Redacted diagnostics provide less direct information during debugging.
- Exact approved diagnostic formatting requires maintenance and verification.
- Structured error propagation may require additional explicit conversion implementations in consuming components.
- Future backend errors may require more sophisticated source-preservation and sensitive diagnostic strategies.
- Execution-related error abstractions may require additional architectural decisions during M04.

## References

### Product Requirements

- [PRD-0001: Qyra](../prd/0001-qyra.md)
- [PRD-0002: Core](../prd/0002-core.md)

### Architectural Decision Records

- [ADR-0002: Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)
- [ADR-0006: Establish Documentation Conventions](0006-establish-documentation-conventions.md)
- [ADR-0007: Establish Core Architectural Boundaries](0007-establish-core-architectural-boundaries.md)
- [ADR-0008: Establish SQL Dialect Representation](0008-establish-sql-dialect-representation.md)
- [ADR-0009: Establish Database Type and Value Representation](0009-establish-database-type-and-value-representation.md)
- [ADR-0010: Establish Compiled Statement and Parameter Representation](0010-establish-compiled-statement-and-parameter-representation.md)

### Technical References

- [Rust Error Trait](https://doc.rust-lang.org/std/error/trait.Error.html)
- [Rust Result](https://doc.rust-lang.org/std/result/enum.Result.html)
- [Rust Option](https://doc.rust-lang.org/std/option/enum.Option.html)
- [Rust Display Trait](https://doc.rust-lang.org/std/fmt/trait.Display.html)
- [Rust Debug Trait](https://doc.rust-lang.org/std/fmt/trait.Debug.html)
- [Rust From Trait](https://doc.rust-lang.org/std/convert/trait.From.html)
- [Rust TryFrom Trait](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)
- [Rust Send Trait](https://doc.rust-lang.org/std/marker/trait.Send.html)
- [Rust Sync Trait](https://doc.rust-lang.org/std/marker/trait.Sync.html)
- [Rust Non-Exhaustive Attribute](https://doc.rust-lang.org/reference/attributes/type_system.html#the-non_exhaustive-attribute)
- [Rust Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
