# ADR-0010: Establish Compiled Statement and Parameter Representation

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** core
- **Related PRDs:** [PRD-0001](../prd/0001-qyra.md), [PRD-0002](../prd/0002-core.md)
- **Related ADRs:** [ADR-0002](0002-establish-crate-dependency-boundaries.md), [ADR-0007](0007-establish-core-architectural-boundaries.md), [ADR-0008](0008-establish-sql-dialect-representation.md), [ADR-0009](0009-establish-database-type-and-value-representation.md)

## Context

Qyra adopts a prepared AST-based approach to SQL query construction.

SQL abstract syntax trees are constructed and compiled by Incant into dialect-specific SQL text and associated bind parameters.

The resulting SQL and parameter values must be transferable between independently implemented workspace components without introducing direct dependencies between query compilation and database execution.

ADR-0008 establishes a shared SQL dialect representation.

ADR-0009 establishes shared logical database type and owned database value representations.

These foundational representations provide the necessary building blocks for an ordered bind parameter collection and a connection-independent compiled statement representation.

Without shared parameter and statement representations, individual components may introduce incompatible compilation outputs, inconsistent parameter ordering, unnecessary ownership complexity, and duplicated validation behavior.

PRD-0002 requires Core to provide:

- Ordered bind parameter representation.
- Compiled SQL statement representation.
- Separation between SQL text and parameter values.
- Target dialect information.
- Meaningful foundational errors.
- Explicit ownership semantics.
- Protection against unintended sensitive value disclosure.

A shared representation is required to establish a consistent boundary between SQL query compilation and future database execution.

## Decision

Qyra adopts two shared foundational representations within `qyra-core`:

- `Parameters`, an owned and ordered collection of database bind values.
- `CompiledStatement`, an owned and connection-independent representation containing SQL text, ordered bind parameters, and target dialect information.

Both representations must remain independent of SQL abstract syntax trees, dialect compilers, concrete database drivers, asynchronous runtimes, and database execution state.

### Module Organization

The parameter and compiled statement capabilities are implemented as separate top-level modules.

| Responsibility                | Source File                         | Module      |
| ----------------------------- | ----------------------------------- | ----------- |
| Ordered bind parameters       | `crates/qyra-core/src/parameter.rs` | `parameter` |
| Compiled SQL statements       | `crates/qyra-core/src/statement.rs` | `statement` |
| Statement construction errors | `crates/qyra-core/src/statement.rs` | `statement` |

The approved public type names are:

| Responsibility                    | Public Type              |
| --------------------------------- | ------------------------ |
| Ordered bind parameter collection | `Parameters`             |
| Compiled SQL statement            | `CompiledStatement`      |
| Statement construction error      | `CompiledStatementError` |

Associated trait implementations and internal helpers initially remain within their corresponding modules.

Additional submodules may be introduced when concrete implementation complexity justifies them, following the incremental capability-based organization established in ADR-0007.

### Internal Dependency Direction

The parameter representation depends on the shared database value representation.

The compiled statement representation depends on the shared dialect and parameter representations.

```mermaid
graph TD
    STATEMENT[CompiledStatement]
    DIALECT[Dialect]
    PARAMETERS[Parameters]
    VALUE[Value]
    DATATYPE[DataType]

    STATEMENT --> DIALECT
    STATEMENT --> PARAMETERS
    PARAMETERS --> VALUE
    VALUE --> DATATYPE
```

Arrows represent dependencies from consuming representations toward their foundational dependencies.

The following dependency constraints apply:

- `Parameters` must not depend on `Dialect`.
- `Parameters` must not depend on `CompiledStatement`.
- `Value` must not depend on `Parameters`.
- `DataType` must not depend on `Value`.
- `Dialect` must remain independent of parameter and statement representations.
- Foundational representations must not depend on future execution contracts.

The resulting dependency relationships must remain acyclic.

### Ordered Bind Parameter Representation

The `Parameters` structure represents an owned and ordered collection of database bind values.

The approved internal storage is:

| Field    | Type         | Visibility |
| -------- | ------------ | ---------- |
| `values` | `Vec<Value>` | Private    |

The dedicated collection wrapper provides an intentional public API for bind parameter construction, inspection, iteration, ownership transfer, and diagnostic formatting.

The underlying collection must not be exposed through unrestricted mutable access.

An individual `Parameter` structure is not required within the initial foundation.

The existing `Value` representation already provides concrete value information, logical type identity, and typed or untyped NULL semantics.

Additional per-parameter metadata may be introduced only when justified by concrete compiler or execution requirements.

### Parameter Ordering

The parameter collection must preserve the exact ordering of supplied values.

The following rules apply:

- Parameters are stored in insertion order.
- Duplicate values are permitted.
- Duplicate values must not be automatically removed.
- Typed and untyped NULL values must be preserved.
- Empty collections are valid.
- Parameter values must not be automatically sorted.
- Parameter values must not be reordered according to logical type.
- Parameter values must not undergo backend-specific conversion during collection construction.

Parameter positions follow zero-based Rust collection indexing.

Database-specific placeholder syntax and numbering must remain independent of the parameter collection.

For example, a compiler targeting PostgreSQL may associate its first positional placeholder with the value stored at collection index zero.

The compiler is responsible for establishing the relationship between SQL placeholders and collection positions.

Core is responsible only for preserving the supplied ordered collection.

Repeated placeholder references do not necessarily correspond to repeated parameter values.

Core must not infer parameter collection contents from SQL placeholder occurrences.

### Empty Parameter Semantics

An empty parameter collection is a valid representation of a statement that requires no bind values.

Empty parameters must remain distinct from parameters containing SQL NULL or empty concrete values.

| Collection Contents    | Parameter Count |
| ---------------------- | --------------- |
| Empty collection       | 0               |
| One untyped NULL       | 1               |
| One typed NULL         | 1               |
| One empty text value   | 1               |
| One empty binary value | 1               |
| Three identical values | 3               |

Parameter count refers exclusively to the number of stored bind values.

It does not represent the number of SQL placeholder occurrences.

### Parameter Ownership

The parameter representation adopts owned-first semantics.

Each stored parameter is an owned `Value` following ADR-0009.

The collection owns its values without requiring explicit lifetime parameters.

The representation must support:

- Construction from owned value collections.
- Sequential insertion of values.
- Borrowing access to stored values.
- Ordered iteration.
- Consuming extraction of the underlying collection.

Ownership transfer must avoid unnecessary cloning and allocation.

Explicit cloning is permitted through the approved `Clone` implementation.

Cloning a collection containing owned text or binary values may incur allocation and copying costs.

Borrowed collection representations, reference-counted storage, and copy-on-write abstractions remain outside the initial implementation scope.

### Parameter Construction

The following inherent construction methods are approved.

| Method          | Input   | Return Type | Responsibility                                                      |
| --------------- | ------- | ----------- | ------------------------------------------------------------------- |
| `new`           | None    | `Self`      | Construct an empty parameter collection.                            |
| `with_capacity` | `usize` | `Self`      | Construct an empty collection with at least the requested capacity. |

Construction must not introduce placeholder syntax, backend-specific metadata, or database compatibility checks.

The `new` method and `Default` implementation must produce equivalent empty collections.

The `with_capacity` method reserves collection storage without inserting parameter values.

Construction from an existing owned vector must use the approved `From<Vec<Value>>` implementation rather than a redundant inherent constructor.

### Parameter Inspection

The following non-consuming inspection methods are approved.

| Method     | Receiver | Input   | Return Type                   |
| ---------- | -------- | ------- | ----------------------------- |
| `len`      | `&self`  | None    | `usize`                       |
| `is_empty` | `&self`  | None    | `bool`                        |
| `get`      | `&self`  | `usize` | `Option<&Value>`              |
| `as_slice` | `&self`  | None    | `&[Value]`                    |
| `iter`     | `&self`  | None    | `std::slice::Iter<'_, Value>` |

Inspection follows these rules:

- `len` returns the number of stored parameter values.
- `is_empty` identifies collections containing no values.
- `get` performs zero-based indexed access.
- `get` returns `None` for an invalid index.
- `as_slice` exposes an immutable borrowed view of the stored values.
- `iter` provides ordered, non-consuming iteration.

Inspection methods must not allocate, clone, reorder, or mutate parameter values.

Constant functions should be used where supported by the declared minimum supported Rust version.

Return values must use `#[must_use]` where appropriate.

### Parameter Mutation

The parameter collection adopts an append-oriented mutation strategy.

The following inherent mutation methods are approved.

| Method  | Receiver    | Input              | Return Type |
| ------- | ----------- | ------------------ | ----------- |
| `push`  | `&mut self` | `impl Into<Value>` | `()`        |
| `clear` | `&mut self` | None               | `()`        |

The `push` method appends one database value to the end of the collection.

It accepts values convertible into the shared `Value` representation.

Conversion behavior must follow the approved contracts established in ADR-0009.

The `push` method returns unit rather than a collection index or database-specific placeholder position.

The `clear` method removes all stored parameter values and leaves the collection empty.

Mutation must preserve the ordering of unaffected values.

The following mutation methods are deferred:

- `pop`
- `insert`
- `remove`
- `get_mut`
- `as_mut_slice`

Arbitrary insertion, removal, replacement, and reordering are not required within the initial foundation.

The collection may be mutated before it is transferred into a compiled statement.

### Consuming Parameter Access

The parameter representation must provide an inherent consuming accessor named `into_vec`.

| Method     | Receiver | Return Type  |
| ---------- | -------- | ------------ |
| `into_vec` | `self`   | `Vec<Value>` |

The accessor transfers ownership of the underlying collection to the consumer.

It must preserve:

- Parameter ordering.
- Concrete parameter values.
- Duplicate values.
- Typed and untyped NULL values.
- Existing owned payloads.

Consuming extraction must not clone individual values or unnecessarily allocate a replacement collection.

Alternative consuming accessor names are excluded to avoid redundant public APIs.

### Parameter Conversion and Collection Interoperability

The parameter representation must support standard-library collection conversion and iteration contracts.

The following trait implementations are approved.

| Trait Implementation                 | Responsibility                                       |
| ------------------------------------ | ---------------------------------------------------- |
| `From<Vec<Value>> for Parameters`    | Construct parameters from an owned value collection. |
| `From<Parameters> for Vec<Value>`    | Recover the owned underlying value collection.       |
| `FromIterator<Value> for Parameters` | Construct parameters from an ordered value iterator. |
| `Extend<Value> for Parameters`       | Append values supplied by an iterator.               |
| `IntoIterator for Parameters`        | Consume parameters through owned iteration.          |
| `IntoIterator for &Parameters`       | Iterate over borrowed parameter values.              |

Conversion from `Vec<Value>` must transfer ownership of the existing collection without unnecessary cloning.

Conversion from `Parameters` into `Vec<Value>` must follow the same ownership-transfer semantics as `into_vec`.

Iterator-based construction and extension must preserve the iteration order supplied by the source iterator.

Owned iteration must yield `Value` items.

Borrowed iteration must yield `&Value` items.

The corresponding iterator representations are:

| Iteration Mode | Iterator Representation       |
| -------------- | ----------------------------- |
| Owned          | `std::vec::IntoIter<Value>`   |
| Borrowed       | `std::slice::Iter<'_, Value>` |

The following interoperability mechanisms are deferred:

- Mutable iteration.
- Generic `FromIterator<T>` for arbitrary convertible source types.
- Generic `Extend<T>` for arbitrary convertible source types.
- Construction directly from borrowed value slices.
- `Index<usize>`.

The following mechanisms are excluded from the initial representation:

- `AsRef<[Value]>`.
- `Deref` exposing the underlying vector.
- `DerefMut` exposing mutable vector operations.

Explicit collection methods must remain the primary access mechanism.

### Parameter Trait Implementations

The `Parameters` structure must derive the following traits.

| Trait       | Responsibility                           |
| ----------- | ---------------------------------------- |
| `Clone`     | Support explicit collection duplication. |
| `PartialEq` | Support ordered structural equality.     |
| `Default`   | Provide an empty parameter collection.   |

The following trait must be implemented manually.

| Trait             | Responsibility                            |
| ----------------- | ----------------------------------------- |
| `std::fmt::Debug` | Provide count-only diagnostic formatting. |

The approved conversion and collection interoperability traits must also be implemented.

The following traits are excluded:

| Trait        | Reason                                                                                           |
| ------------ | ------------------------------------------------------------------------------------------------ |
| `Copy`       | The collection owns dynamically allocated storage.                                               |
| `Eq`         | Stored values may contain floating-point values that do not satisfy complete equality semantics. |
| `Hash`       | No compatible complete value hashing semantics have been established.                            |
| `PartialOrd` | Parameters have no required natural ordering.                                                    |
| `Ord`        | No total ordering is required.                                                                   |
| `Display`    | Avoid accidental parameter disclosure.                                                           |
| `Deref`      | Preserve the intentional collection API.                                                         |
| `DerefMut`   | Prevent unrestricted mutable access to the underlying collection.                                |

Additional trait implementations require concrete consumer justification.

### Parameter Equality Semantics

Parameter equality follows ordinary Rust structural collection equality.

Two parameter collections compare equally when:

- Their lengths are equal.
- Corresponding values compare equally.
- Values appear in the same order.

Equality must follow the `Value` comparison semantics established in ADR-0009.

Typed and untyped NULL values retain their structural distinctions.

Values with different logical variants compare unequally.

Floating-point values retain ordinary Rust equality semantics, including the non-reflexive equality behavior of NaN.

Parameter collection equality does not represent SQL comparison, SQL NULL comparison, or database-specific coercion.

### Parameter Diagnostic Behavior

The `Parameters` structure must implement `Debug` manually.

Default diagnostic formatting must expose only the number of stored parameter values.

Diagnostic formatting must not expose:

- Concrete parameter payloads.
- Individual parameter logical types.
- Individual NULL type metadata.
- Parameter storage capacity.
- Internal allocation details.

An illustrative diagnostic representation is:

`Parameters { len: 3 }`

The example establishes the intended disclosure policy rather than finalized diagnostic formatting.

Both ordinary and alternate `Debug` formatting must preserve the same disclosure restrictions.

Consumers requiring access to individual parameter values must explicitly use the approved collection inspection or extraction APIs.

Exact diagnostic formatting and diagnostic field naming must be confirmed before implementation.

### Compiled Statement Representation

The `CompiledStatement` structure represents a connection-independent SQL statement and its associated bind values.

The approved fields are:

| Field        | Type         | Visibility |
| ------------ | ------------ | ---------- |
| `dialect`    | `Dialect`    | Private    |
| `sql`        | `String`     | Private    |
| `parameters` | `Parameters` | Private    |

Each compiled statement must contain:

- An explicitly selected target SQL dialect.
- Owned SQL text.
- An owned ordered parameter collection.

The representation must remain independent of the original SQL abstract syntax tree and the compiler that produced it.

Compiled statements may originate from an Incant dialect compiler or from explicitly supplied SQL text.

The representation does not guarantee that its contents were produced by a Qyra compiler.

### Compiled Statement and Prepared Statement Distinction

A compiled statement must remain distinct from a database-prepared statement.

| Representation              | Responsibility                                         |
| --------------------------- | ------------------------------------------------------ |
| SQL abstract syntax tree    | Structured query representation.                       |
| Compiled statement          | SQL text, ordered bind parameters, and target dialect. |
| Prepared statement contract | Shared preparation and execution behavior.             |
| Backend prepared statement  | Backend-specific prepared statement resource.          |

The compiled statement representation must not contain:

- Database connections.
- Connection identifiers.
- Server-side statement identifiers.
- Prepared statement handles.
- Transaction handles.
- Asynchronous runtime handles.
- Execution results.
- Statement execution state.
- Backend-specific encoded parameters.

Prepared statement ownership, lifecycle, caching, and execution contracts remain deferred until M04 and subsequent database driver development.

### Compiled Statement Ownership

The compiled statement representation adopts owned-first semantics.

The SQL string and parameter collection must be owned by the compiled statement.

The target dialect is stored as the lightweight copyable `Dialect` representation established in ADR-0008.

The representation must not require explicit lifetime parameters.

Ownership of the compiled statement may be transferred independently of:

- The original SQL abstract syntax tree.
- The compiler.
- The database connection.
- The database driver.
- The asynchronous runtime.

Borrowing access must remain available without requiring ownership transfer or cloning.

### Compiled Statement Immutability

The compiled statement representation must expose an immutable public API after successful construction.

All fields must remain private.

Public inspection methods must not permit mutation of the stored SQL, dialect, or parameter collection.

The following methods are excluded:

- `set_sql`
- `set_dialect`
- `set_parameters`
- `sql_mut`
- `parameters_mut`

Consumers requiring modifications must consume the compiled statement, recover its owned components, and construct a new compiled statement.

This preserves the approved representation invariants and reduces accidental inconsistencies between SQL text and associated parameter values.

Public immutability does not establish SQL syntax correctness or placeholder compatibility.

### Compiled Statement Construction

The compiled statement representation must provide a public fallible constructor named `new`.

The approved constructor argument order is:

| Position | Argument     | Accepted Type           |
| -------- | ------------ | ----------------------- |
| 0        | `dialect`    | `Dialect`               |
| 1        | `sql`        | `impl Into<String>`     |
| 2        | `parameters` | `impl Into<Parameters>` |

The return type is `Result<Self, CompiledStatementError>`.

Construction must require an explicitly selected dialect.

The constructor must accept owned SQL strings and supported convertible SQL string inputs.

The constructor must accept owned parameter collections and supported convertible parameter collection inputs.

Existing owned SQL and parameter storage must be transferred without unnecessary cloning.

A builder abstraction is not required because all necessary statement components can be supplied directly.

The constructor must remain publicly accessible to independent workspace components.

### Compiled Statement Validation

Core validates representation invariants rather than SQL grammar or database compatibility.

The constructor must reject:

- Empty SQL strings.
- SQL strings containing only whitespace.
- SQL strings containing an embedded NUL character.

Empty and whitespace-only SQL must produce `CompiledStatementError::EmptySql`.

SQL containing an embedded NUL character must produce `CompiledStatementError::ContainsNul`.

Whitespace-only validation follows the standard Rust string trimming behavior.

Whitespace inspection is performed only for validation.

Successfully constructed statements must preserve their original SQL text without trimming, normalization, rewriting, or formatting changes.

Empty parameter collections must be accepted.

The NUL restriction is a foundational representation and portability policy.

It must not be interpreted as complete SQL validation.

### Validation Responsibility Boundaries

The following validation responsibilities remain separated.

| Validation                                    | Responsible Component                |
| --------------------------------------------- | ------------------------------------ |
| Empty SQL text                                | Core                                 |
| Whitespace-only SQL text                      | Core                                 |
| Embedded NUL characters                       | Core                                 |
| Presence of required statement components     | Core                                 |
| SQL placeholder generation                    | Incant                               |
| SQL placeholder ordering and reuse            | Incant                               |
| Placeholder-to-parameter correspondence       | Incant and database drivers          |
| Backend parameter count limits                | Incant and database drivers          |
| Logical value compatibility                   | Database drivers                     |
| Target dialect compatibility during execution | Database drivers                     |
| Backend capability compatibility              | Database drivers and database engine |
| SQL grammar validation                        | Database engine                      |
| SQL schema compatibility                      | Database engine                      |
| Multiple statement execution restrictions     | Database drivers and database engine |

Core must not introduce a SQL parser, tokenizer, placeholder counter, or dialect compiler solely to validate compiled statements.

The presence of a `Dialect` value does not prove that the supplied SQL text is compatible with that dialect.

Successful construction establishes only the approved foundational representation invariants.

### Placeholder Validation Exclusion

Core must not infer parameter count compatibility by counting SQL placeholder occurrences.

Placeholder syntax and semantics differ between supported database dialects.

Repeated placeholders, quoted literals, comments, and backend-specific SQL syntax may affect the interpretation of parameter references.

For example:

| Illustrative PostgreSQL SQL | Expected Bind Values |
| --------------------------- | -------------------- |
| `SELECT $1`                 | One value.           |
| `SELECT $1, $1`             | One value.           |
| `SELECT $1, $2`             | Two values.          |
| `SELECT '$1'`               | No values.           |

These examples demonstrate why parameter count and placeholder occurrence count are separate concepts.

The compiled statement representation must preserve the supplied parameter collection without attempting to infer, correct, or validate placeholder correspondence.

### Raw SQL Construction

The public constructor permits explicitly supplied SQL text that was not generated by Incant.

Such construction must remain possible without requiring a SQL abstract syntax tree.

Consumers constructing raw SQL are responsible for ensuring that:

- SQL text is appropriate for the selected dialect.
- SQL fragments and identifiers originate from trusted or correctly validated sources.
- Parameter placeholders correspond to supplied bind values.
- Backend-specific execution constraints are respected.

Successful compiled statement construction does not guarantee that SQL is syntactically valid, semantically valid, safe, or executable.

Separating SQL text from parameter values enables parameterized execution when the responsible compiler and database driver use those parameters correctly.

The representation itself must not be described as providing an unconditional guarantee against SQL injection.

### Compiled Statement Inspection

The following inherent inspection methods are approved.

| Method            | Receiver | Return Type   | Responsibility                                          |
| ----------------- | -------- | ------------- | ------------------------------------------------------- |
| `dialect`         | `&self`  | `Dialect`     | Return the target SQL dialect.                          |
| `sql`             | `&self`  | `&str`        | Borrow the original SQL text.                           |
| `parameters`      | `&self`  | `&Parameters` | Borrow the ordered parameter collection.                |
| `parameter_count` | `&self`  | `usize`       | Return the number of stored bind values.                |
| `has_parameters`  | `&self`  | `bool`        | Identify statements containing at least one bind value. |

Inspection must not allocate, clone, mutate, normalize, or reorder statement contents.

The target dialect accessor returns a copy of the stored dialect identity.

The SQL accessor returns a borrowed string slice.

The parameter accessor returns an immutable reference to the stored parameter collection.

The `parameter_count` method must delegate to the underlying collection length.

The `has_parameters` method must reflect whether the underlying parameter collection is nonempty.

Constant functions should be used where compatible with the declared minimum supported Rust version.

Return values must use `#[must_use]` where appropriate.

### Consuming Compiled Statement Access

The compiled statement representation must provide an inherent consuming accessor named `into_parts`.

| Method       | Receiver | Return Type                     |
| ------------ | -------- | ------------------------------- |
| `into_parts` | `self`   | `(Dialect, String, Parameters)` |

The returned tuple order must correspond to the constructor argument order.

| Position | Component                   |
| -------- | --------------------------- |
| 0        | Target dialect.             |
| 1        | Owned SQL string.           |
| 2        | Owned parameter collection. |

Consuming extraction must transfer ownership of all stored components without unnecessary allocation or cloning.

The original SQL text, parameter ordering, and value contents must remain unchanged.

Separate consuming accessors that discard other statement components are deferred.

A dedicated parameterless constructor is not required within the initial implementation.

Consumers may construct parameterless statements by supplying an empty `Parameters` collection.

### Compiled Statement Construction Errors

Fallible statement construction uses a dedicated error enumeration named `CompiledStatementError`.

The error belongs to the compiled statement capability and is initially defined within `statement.rs`.

The error enumeration must use the `#[non_exhaustive]` attribute.

The approved variants are:

| Variant       | Representation | Condition                                      |
| ------------- | -------------- | ---------------------------------------------- |
| `EmptySql`    | Unit variant   | SQL text is empty or contains only whitespace. |
| `ContainsNul` | Unit variant   | SQL text contains a NUL character.             |

Construction errors must not contain the original SQL text or associated parameter values.

The error representation must:

- Require no external dependencies.
- Require no heap allocation for stored error information.
- Provide meaningful human-readable diagnostics.
- Implement standard-library error traits.
- Avoid retaining sensitive SQL or parameter data.
- Remain independent of backend-specific error representations.

The error variants have no underlying error sources because the failures originate directly from representation validation.

A generalized Core error type is not required for statement construction.

### Construction Error Trait Implementations

The `CompiledStatementError` enumeration must derive the following traits.

| Trait       | Responsibility                                |
| ----------- | --------------------------------------------- |
| `Debug`     | Provide developer-facing error diagnostics.   |
| `Clone`     | Support explicit error duplication.           |
| `Copy`      | Provide lightweight copyable error semantics. |
| `PartialEq` | Support error identity comparison.            |
| `Eq`        | Establish complete error equality semantics.  |

The following traits must be implemented manually.

| Trait               | Responsibility                                      |
| ------------------- | --------------------------------------------------- |
| `std::fmt::Display` | Provide human-readable construction error messages. |
| `std::error::Error` | Support standard Rust error handling.               |

Illustrative diagnostic messages include:

| Variant       | Proposed Diagnostic Message               |
| ------------- | ----------------------------------------- |
| `EmptySql`    | SQL text must not be empty.               |
| `ContainsNul` | SQL text must not contain NUL characters. |

Exact diagnostic message wording must be confirmed before implementation.

SQL compilation errors, placeholder mismatch errors, backend incompatibility errors, and execution errors must not be introduced into this construction error enumeration.

Those errors belong to the components responsible for the corresponding operations.

### Compiled Statement Trait Implementations

The `CompiledStatement` structure must derive the following traits.

| Trait       | Responsibility                          |
| ----------- | --------------------------------------- |
| `Clone`     | Support explicit statement duplication. |
| `PartialEq` | Support structural statement equality.  |

The following trait must be implemented manually.

| Trait             | Responsibility                          |
| ----------------- | --------------------------------------- |
| `std::fmt::Debug` | Provide redacted statement diagnostics. |

The following traits are excluded.

| Trait        | Reason                                                            |
| ------------ | ----------------------------------------------------------------- |
| `Copy`       | SQL and parameter storage are owned.                              |
| `Default`    | Valid construction requires an explicit dialect and nonempty SQL. |
| `Eq`         | Parameter values do not satisfy complete equality semantics.      |
| `Hash`       | Compatible parameter hashing semantics are not established.       |
| `PartialOrd` | Compiled statements have no required natural ordering.            |
| `Ord`        | No total ordering is required.                                    |
| `Display`    | Avoid accidental SQL and parameter disclosure.                    |

Additional conversions from standalone strings or parameter collections are excluded because valid statement construction requires all three approved components.

The fallible constructor must remain the primary statement construction mechanism.

### Compiled Statement Equality Semantics

Compiled statement equality follows ordinary Rust structural equality.

Equality is determined by:

- Target dialect identity.
- Exact SQL string contents.
- Ordered parameter equality.

Two statements with different target dialects compare unequally.

Two statements with different SQL text compare unequally, even when their SQL is semantically equivalent.

SQL whitespace, formatting, comments, and letter casing are not normalized for equality comparison.

Parameter ordering remains significant.

Floating-point parameter comparison follows the ordinary Rust semantics established in ADR-0009.

Statements containing NaN parameters may compare unequally to themselves.

Structural statement equality must not be interpreted as:

- SQL semantic equivalence.
- Query execution equivalence.
- Database result equivalence.
- Query plan equivalence.
- Prepared statement cache identity.

Prepared statement cache identity requires a separate execution-related design when appropriate.

### Compiled Statement Diagnostic Behavior

The compiled statement representation must implement `Debug` manually.

SQL text and concrete parameter values may contain sensitive information.

Default diagnostic formatting must expose only:

- Target dialect identity.
- Parameter count.

The SQL text must be redacted.

The following information must not be exposed through ordinary or alternate `Debug` formatting:

- Original SQL text.
- SQL literals.
- SQL comments.
- SQL identifiers.
- Concrete parameter payloads.
- Individual parameter logical types.
- Individual NULL metadata.
- SQL string length.
- Internal allocation details.

An illustrative diagnostic representation is:

`CompiledStatement { dialect: Postgres, sql: <redacted>, parameter_count: 2 }`

The example establishes the intended disclosure policy rather than finalized diagnostic formatting.

Consumers requiring actual SQL text or individual bind values must explicitly use the approved accessors.

Diagnostic redaction must not alter the stored SQL text or parameter contents.

Redacted diagnostics do not replace application-level responsibility for protecting sensitive information after explicit extraction.

### Architectural Integration

The parameter and compiled statement representations establish the boundary between SQL compilation and database execution.

```mermaid
flowchart TD
    AST[Incant SQL AST]
    COMPILER[Dialect Compiler]
    STATEMENT[Core CompiledStatement]
    DIALECT[Target Dialect]
    SQL[Owned SQL Text]
    PARAMETERS[Ordered Parameters]
    DRIVER[Database Driver]
    DATABASE[Database Engine]

    AST --> COMPILER
    COMPILER --> STATEMENT

    STATEMENT --> DIALECT
    STATEMENT --> SQL
    STATEMENT --> PARAMETERS

    DIALECT --> DRIVER
    SQL --> DRIVER
    PARAMETERS --> DRIVER

    DRIVER --> DATABASE
```

This diagram represents conceptual data flow rather than Cargo dependency relationships.

Incant produces compiled statements.

Core defines and preserves their shared representation.

Database drivers consume compiled statements and perform applicable compatibility checks, parameter encoding, statement preparation, and execution.

Core must not depend on the components that produce or consume its representations.

### Architectural Responsibility Boundaries

The following responsibilities remain separated according to their designated components.

| Responsibility                            | Owning Component                            |
| ----------------------------------------- | ------------------------------------------- |
| Ordered bind value storage                | `qyra-core`                                 |
| Parameter collection manipulation         | `qyra-core`                                 |
| Compiled SQL representation               | `qyra-core`                                 |
| Basic statement representation validation | `qyra-core`                                 |
| Sensitive diagnostic redaction            | `qyra-core`                                 |
| SQL abstract syntax tree                  | `qyra-incant`                               |
| SQL placeholder generation                | `qyra-incant`                               |
| SQL placeholder ordering and reuse        | `qyra-incant`                               |
| SQL compilation                           | `qyra-incant`                               |
| SQL identifier quoting                    | `qyra-incant`                               |
| SQL literal rendering                     | `qyra-incant`                               |
| Backend parameter compatibility           | Database drivers                            |
| Backend parameter encoding                | Database drivers                            |
| Execution dialect compatibility           | Database drivers                            |
| Prepared statement contracts              | Future Core execution contracts             |
| Concrete statement preparation            | Database drivers                            |
| Prepared statement caching                | Future execution layer and database drivers |
| Concrete statement execution              | Database drivers                            |
| SQL grammar and semantic validation       | Database engine                             |

Backend-specific behavior must not be introduced into the shared representations solely for consumer convenience.

### Public API Exposure

The parameter and compiled statement capabilities must provide explicit crate-root re-exports alongside intentional public module access.

The approved public access paths are:

| Public Item                  | Access Path                                    |
| ---------------------------- | ---------------------------------------------- |
| Ordered bind parameters      | `qyra_core::Parameters`                        |
| Ordered bind parameters      | `qyra_core::parameter::Parameters`             |
| Compiled statement           | `qyra_core::CompiledStatement`                 |
| Compiled statement           | `qyra_core::statement::CompiledStatement`      |
| Statement construction error | `qyra_core::CompiledStatementError`            |
| Statement construction error | `qyra_core::statement::CompiledStatementError` |

Crate-root re-exports must be explicit.

Wildcard re-exports must not be introduced.

Internal storage fields, validation helpers, and implementation details must remain private unless an approved consumer requirement justifies broader visibility.

### Dependency Constraints

The parameter and compiled statement capabilities must:

- Depend only on the Rust standard library and approved Core representations.
- Introduce no external dependencies.
- Introduce no dependencies on other Qyra crates.
- Introduce no mandatory asynchronous runtime dependencies.
- Contain no unsafe code.

These constraints follow the architectural boundaries established in ADR-0007.

### Documentation Requirements

The parameter and compiled statement capabilities must include concise module-level documentation.

Public API documentation must describe:

- Parameter collection semantics.
- Parameter ordering and indexing.
- Empty collection behavior.
- Parameter ownership and borrowing.
- Parameter construction and mutation.
- Collection conversions and iteration.
- Compiled statement representation.
- Constructor argument order.
- Representation validation rules.
- Raw SQL construction responsibilities.
- Statement immutability.
- Statement ownership transfer.
- Structural equality semantics.
- Construction error behavior.
- Sensitive diagnostic redaction.
- The distinction between compiled and prepared statements.
- Backend-specific responsibility boundaries.

Usage examples should demonstrate:

- Empty parameter construction.
- Primitive parameter insertion.
- Typed and untyped NULL parameters.
- Ordered parameter inspection.
- Iterator-based parameter construction.
- Owned and borrowed parameter iteration.
- Conversion between parameters and owned value vectors.
- Successful compiled statement construction.
- Parameterless statement construction.
- Statement inspection.
- Consuming statement extraction.
- Construction failure handling.
- Redacted diagnostic formatting.

Executable documentation examples must be provided whenever practical.

### Verification Requirements

The parameter and compiled statement capabilities must include applicable unit tests and documentation tests.

#### Parameter Verification

| Verification              | Expected Behavior                                                             |
| ------------------------- | ----------------------------------------------------------------------------- |
| Empty construction        | `new` produces an empty collection.                                           |
| Default construction      | `Default` produces an equivalent empty collection.                            |
| Capacity construction     | Storage provides at least the requested capacity without inserting values.    |
| Primitive insertion       | Supported primitive conversions produce the expected database values.         |
| Insertion ordering        | Appended values preserve their original order.                                |
| Duplicate values          | Duplicate parameters remain present.                                          |
| Typed NULL preservation   | Intended logical type information remains intact.                             |
| Untyped NULL preservation | Untyped NULL remains distinct from typed NULL.                                |
| Length inspection         | Collection length matches stored values.                                      |
| Empty inspection          | Empty and nonempty collections are correctly distinguished.                   |
| Indexed access            | Valid zero-based indexes return corresponding values.                         |
| Invalid indexed access    | Invalid indexes return `None`.                                                |
| Slice inspection          | Borrowed slices preserve collection ordering.                                 |
| Borrowed iteration        | Iteration yields references in stored order.                                  |
| Owned iteration           | Iteration transfers values in stored order.                                   |
| Iterator construction     | Collection construction preserves source iteration order.                     |
| Collection extension      | Supplied values are appended in source iteration order.                       |
| Clearing                  | All parameter values are removed.                                             |
| Vector conversion         | Conversion from an owned vector preserves values and ownership.               |
| Reverse vector conversion | Conversion into an owned vector preserves values and ownership.               |
| Consuming extraction      | `into_vec` returns the original owned collection without unnecessary cloning. |
| Structural equality       | Equality follows ordered value comparison semantics.                          |
| Floating-point equality   | NaN and signed zero follow approved value semantics.                          |
| Diagnostic formatting     | Only parameter count is exposed.                                              |
| Alternate diagnostics     | Alternate Debug formatting does not disclose individual values or types.      |

#### Compiled Statement Verification

| Verification                     | Expected Behavior                                                                   |
| -------------------------------- | ----------------------------------------------------------------------------------- |
| Successful construction          | Dialect, SQL text, and parameters are preserved.                                    |
| Empty SQL rejection              | Empty SQL produces `EmptySql`.                                                      |
| Whitespace-only rejection        | Whitespace-only SQL produces `EmptySql`.                                            |
| Embedded NUL rejection           | SQL containing NUL produces `ContainsNul`.                                          |
| SQL preservation                 | Original SQL formatting and whitespace remain unchanged.                            |
| Empty parameters                 | Statements without bind values are accepted.                                        |
| Dialect inspection               | The supplied target dialect is returned.                                            |
| SQL inspection                   | The original SQL text is borrowed without cloning.                                  |
| Parameter inspection             | The stored parameters are borrowed without cloning.                                 |
| Parameter count                  | The count matches the number of stored bind values.                                 |
| Parameter presence               | Empty and nonempty parameter collections are correctly distinguished.               |
| Consuming extraction             | All owned components are returned in the approved order.                            |
| Constructor round-trip           | Reconstructing a statement from its consumed components preserves those components. |
| Structural equality              | Equality compares dialect, exact SQL text, and ordered parameter values.            |
| SQL formatting differences       | Different SQL text remains structurally unequal.                                    |
| Parameter order differences      | Equality follows ordered parameter comparison.                                      |
| Validation boundaries            | Nonempty SQL without NUL is not rejected solely because its SQL syntax is invalid.  |
| Placeholder validation exclusion | Construction does not infer compatibility from placeholder occurrences.             |
| Diagnostic redaction             | Original SQL text and concrete parameter payloads are not disclosed.                |
| Alternate diagnostics            | Alternate Debug formatting preserves the approved disclosure restrictions.          |
| Error diagnostics                | Construction errors do not retain or disclose supplied SQL or parameters.           |
| Dependency constraints           | No external or internal workspace dependencies are introduced.                      |

The implementation must comply with applicable workspace formatting, Rust, Clippy, Rustdoc, and minimum supported Rust version requirements.

### Requirements Traceability

This decision contributes to the following requirements established in PRD-0002.

| Requirement      | Contribution                                           |
| ---------------- | ------------------------------------------------------ |
| CORE-FR-006      | Ordered bind parameter representation.                 |
| CORE-FR-007      | Compiled SQL statement representation.                 |
| CORE-FR-008      | Separation between SQL text and bind values.           |
| CORE-FR-009      | Target dialect preservation.                           |
| CORE-FR-010      | Meaningful statement construction errors.              |
| CORE-NFR-001     | Independence from other Qyra crates.                   |
| CORE-NFR-002     | Backend-independent representations.                   |
| CORE-NFR-003     | Zero initial external dependencies.                    |
| CORE-NFR-005–006 | Workspace Rust, Clippy, and Rustdoc compliance.        |
| CORE-NFR-007–008 | Documentation and verification coverage.               |
| CORE-NFR-009     | Minimum supported Rust version compatibility.          |
| CORE-NFR-011     | Prohibition of unsafe code.                            |
| CORE-NFR-012     | Explicit ownership and borrowing semantics.            |
| CORE-NFR-013     | Protection against sensitive SQL and value disclosure. |
| CORE-NFR-014     | Predictable and consistent public APIs.                |
| CORE-NFR-015     | Meaningful construction error information.             |
| CORE-NFR-016     | Avoidance of unnecessary allocation and cloning.       |
| CORE-NFR-017     | Avoidance of premature foundational abstractions.      |

The primary acceptance criteria addressed by this decision are:

- CORE-AC-006 — Ordered bind parameter representation.
- CORE-AC-007 — Compiled SQL and parameter representation.
- CORE-AC-008 — Target dialect preservation.
- CORE-AC-009 — Applicable foundational errors.
- CORE-AC-014 — Sensitive diagnostic protection.

CORE-AC-015 requires subsequent verification through Incant integration.

Additional applicable acceptance criteria must be verified during implementation and subsequent component integration.

## Alternatives Considered

### Direct Value Vector

Represent bind parameters directly through `Vec<Value>` without a dedicated collection abstraction.

This approach minimizes the number of public types and provides immediate access to standard vector functionality.

However, it provides less control over parameter-specific contracts, mutation boundaries, diagnostic behavior, and future representation changes.

A dedicated collection wrapper provides a more intentional parameter API.

### Individual Parameter Structures

Represent each bind parameter through a structure containing its value and additional metadata.

This approach may support parameter names, explicit positions, backend type hints, and additional encoding information.

However, the initial requirements do not justify these additional abstractions.

The approved `Value` representation already contains sufficient logical type and NULL information for the initial foundation.

### Borrowed Parameter and Statement Representations

Represent parameter collections and SQL statements through borrowed values and explicit lifetime parameters.

This approach may reduce allocation for certain workloads but introduces additional lifetime complexity and ownership restrictions between independent components.

Owned-first representations provide a simpler initial communication boundary.

Borrowed representations may be evaluated when measurable performance requirements justify their introduction.

### Mutable Compiled Statements

Allow consumers to replace SQL text, dialect information, or bind parameters after construction.

This approach provides convenient modification but may invalidate constructor invariants or introduce inconsistencies between SQL and associated parameters.

An immutable public representation provides clearer ownership and modification boundaries.

### Infallible Statement Construction

Allow compiled statements to contain arbitrary SQL text without representation validation.

This approach simplifies construction but permits empty, whitespace-only, and embedded-NUL SQL representations.

A fallible constructor establishes basic representation invariants without introducing SQL grammar validation.

### Comprehensive SQL Validation Within Core

Validate SQL syntax, placeholder correspondence, parameter count, and backend compatibility during compiled statement construction.

This approach may detect additional errors before execution but requires dialect-aware SQL interpretation and backend-specific behavior.

Such responsibilities violate Core's architectural boundaries and duplicate functionality belonging to Incant and database drivers.

### Connection-Specific Compiled Statements

Associate compiled statements directly with database connections or backend-prepared statement resources.

This approach may simplify particular execution workflows but couples compilation output to concrete execution infrastructure and resource lifecycles.

A connection-independent representation preserves the separation between compilation and execution.

### Unrestricted Statement Diagnostics

Expose original SQL text and parameter contents through ordinary diagnostic formatting.

This approach provides detailed debugging information but introduces unnecessary risk of sensitive SQL and database value disclosure.

Redacted diagnostics better satisfy the approved security requirements.

### Dedicated Parameters and Immutable Compiled Statements

Provide an owned parameter collection wrapper and an immutable, connection-independent compiled statement representation.

Preserve explicit parameter ordering, standard-library collection interoperability, basic representation validation, ownership transfer, and redacted diagnostics.

This approach satisfies the approved foundational requirements while maintaining architectural independence from SQL compilation and database execution.

This alternative was selected.

## Consequences

### Positive

- Consistent parameter representation across Qyra components.
- Explicit preservation of parameter ordering.
- Preservation of duplicate values and SQL NULL semantics.
- Clear distinction between empty parameters and explicit NULL values.
- Intentional parameter collection APIs.
- Standard-library collection interoperability.
- Predictable owned-first semantics.
- Allocation-free borrowing access.
- Ownership-preserving consuming extraction.
- Consistent compilation output across SQL dialects.
- Explicit separation between SQL text and bind values.
- Preservation of target dialect information.
- Immutable public compiled statement representation.
- Basic representation validation without backend coupling.
- Meaningful construction errors.
- Protection against unintended SQL and parameter disclosure.
- Clear separation between compiled and prepared statements.
- Compatibility with future asynchronous execution contracts.
- Zero initial external dependencies.
- Consistency with established Core architectural boundaries.

### Negative

- Dedicated collection wrappers require additional implementation and maintenance.
- The intentionally limited parameter mutation API may require additional operations when future compiler requirements emerge.
- Owned SQL strings and parameter collections may require allocation.
- Cloning statements may incur allocation and copying costs.
- Fallible construction introduces error handling requirements for consumers.
- Immutable statements must be consumed and reconstructed when modifications are required.
- Core cannot guarantee SQL syntax correctness.
- Core cannot guarantee placeholder-to-parameter correspondence.
- Backend-specific compatibility requires additional consumer validation.
- Structural equality does not establish SQL semantic equivalence.
- Floating-point parameter semantics prevent complete statement equality.
- Redacted diagnostics provide less direct information during debugging.
- Future execution requirements may reveal additional parameter metadata needs.
- Prepared statement lifecycle and caching require separate architectural decisions.

## References

### Product Requirements

- [PRD-0001: Qyra](../prd/0001-qyra.md)
- [PRD-0002: Core](../prd/0002-core.md)

### Architectural Decision Records

- [ADR-0002: Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)
- [ADR-0007: Establish Core Architectural Boundaries](0007-establish-core-architectural-boundaries.md)
- [ADR-0008: Establish SQL Dialect Representation](0008-establish-sql-dialect-representation.md)
- [ADR-0009: Establish Database Type and Value Representation](0009-establish-database-type-and-value-representation.md)

### Technical References

- [Rust Structures](https://doc.rust-lang.org/reference/items/structs.html)
- [Rust Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [Rust String](https://doc.rust-lang.org/std/string/struct.String.html)
- [Rust From Trait](https://doc.rust-lang.org/std/convert/trait.From.html)
- [Rust Into Trait](https://doc.rust-lang.org/std/convert/trait.Into.html)
- [Rust FromIterator Trait](https://doc.rust-lang.org/std/iter/trait.FromIterator.html)
- [Rust Extend Trait](https://doc.rust-lang.org/std/iter/trait.Extend.html)
- [Rust IntoIterator Trait](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html)
- [Rust Default Trait](https://doc.rust-lang.org/std/default/trait.Default.html)
- [Rust PartialEq Trait](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html)
- [Rust Debug Trait](https://doc.rust-lang.org/std/fmt/trait.Debug.html)
- [Rust Error Trait](https://doc.rust-lang.org/std/error/trait.Error.html)
- [PostgreSQL PREPARE](https://www.postgresql.org/docs/current/sql-prepare.html)
- [SQLite SQL Parameters](https://www.sqlite.org/lang_expr.html#parameters)
- [MySQL Prepared Statements](https://dev.mysql.com/doc/refman/en/sql-prepared-statements.html)
