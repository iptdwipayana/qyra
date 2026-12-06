# ADR-0008: Establish SQL Dialect Representation

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** core
- **Related PRDs:** [PRD-0001](../prd/0001-qyra.md), [PRD-0002](../prd/0002-core.md)
- **Related ADRs:** [ADR-0002](0002-establish-crate-dependency-boundaries.md), [ADR-0007](0007-establish-core-architectural-boundaries.md)

## Context

Qyra is designed to support multiple relational database engines through independently implemented database drivers and dialect-aware SQL compilation.

SQL dialect identification is required by query construction, compiled statement representation, database connectivity, and future execution contracts.

Without a shared dialect representation, individual components may introduce incompatible identifiers, inconsistent naming conventions, duplicated representations, and unnecessary backend-specific dependencies.

PRD-0002 establishes an enumeration-first approach to SQL dialect identification as part of the Core Foundation milestone.

A shared dialect representation is required to identify supported SQL dialects consistently while preserving the responsibility boundaries established in ADR-0007.

## Decision

Qyra adopts a shared, non-exhaustive enumeration named `Dialect` within `qyra-core`.

The representation identifies SQL dialects without implementing dialect-specific SQL compilation, concrete database behavior, or database capability detection.

### Responsibility

The dialect representation is responsible for:

- Identifying supported SQL dialects.
- Comparing dialect identities.
- Providing canonical textual representations.
- Parsing supported textual dialect identifiers.
- Providing meaningful errors for unsupported textual identifiers.

The dialect representation must not be responsible for:

- SQL generation and compilation.
- SQL identifier quoting.
- SQL placeholder generation.
- Backend-specific SQL type mapping.
- Database connection configuration.
- Database protocol identification.
- Database version detection.
- Database capability detection.
- Database authentication or execution.

Dialect-specific SQL compilation belongs to `qyra-incant`.

Concrete database behavior belongs to the responsible database driver.

Database capability identification may be introduced through future shared execution contracts when justified by M04 requirements.

### Module Organization

The dialect capability is implemented as a top-level module within `qyra-core`.

| Property      | Approved Name                     |
| ------------- | --------------------------------- |
| Source File   | `crates/qyra-core/src/dialect.rs` |
| Module        | `dialect`                         |
| Enumeration   | `Dialect`                         |
| Parsing Error | `ParseDialectError`               |

The initial implementation keeps the dialect representation and its associated parsing error within the same source file.

Additional submodules may be introduced when implementation complexity justifies them, following the incremental capability-based organization established in ADR-0007.

### Dialect Representation

The `Dialect` enumeration initially contains three unit variants.

| Variant    | SQL Dialect |
| ---------- | ----------- |
| `Postgres` | PostgreSQL  |
| `Sqlite`   | SQLite      |
| `MySql`    | MySQL       |

Each variant represents a dialect identity rather than a concrete database connection, database server, or dialect compiler.

Dialect identities must not contain backend-specific implementation state.

Identifying a dialect does not imply that its corresponding SQL compiler or database driver has been implemented.

### Extensibility

The `Dialect` enumeration must use the `#[non_exhaustive]` attribute.

This allows additional dialect identities to be introduced in future releases while requiring external consumers to account for potentially unsupported or newly introduced variants.

Consumers outside `qyra-core` must not assume that the currently defined variants represent every possible future dialect.

Consumers that do not support a particular dialect must handle it explicitly rather than silently selecting an alternative dialect.

The initial representation does not support arbitrary custom dialect identifiers.

A custom dialect extension mechanism may be considered through a subsequent architectural decision when concrete requirements justify it.

### Ownership and Value Semantics

The dialect representation uses lightweight, copyable value semantics.

Dialect identities do not require:

- Heap allocation.
- Reference counting.
- Borrowed data.
- Explicit lifetime parameters.
- Backend-specific state.
- External dependencies.

The representation must support equality comparison and hashing.

Numeric discriminant values are not part of the public API contract.

Consumers must not rely on the enumeration's numeric discriminants, memory layout, or declaration order as stable representations.

### Canonical String Representation

Each dialect identity has a stable canonical lowercase string representation.

| Variant    | Canonical String |
| ---------- | ---------------- |
| `Postgres` | `postgres`       |
| `Sqlite`   | `sqlite`         |
| `MySql`    | `mysql`          |

Canonical strings provide consistent textual identifiers for diagnostics, configuration, command-line integration, and other applicable consumers.

Canonical string representations must remain independent of human-readable database product names.

The canonical representation must not require heap allocation.

Changes to established canonical strings must be evaluated as potential public API compatibility changes.

### Public Methods

The following inherent methods are approved for the initial dialect representation.

| Method        | Receiver | Return Type    | Responsibility                               |
| ------------- | -------- | -------------- | -------------------------------------------- |
| `as_str`      | `self`   | `&'static str` | Return the canonical dialect identifier.     |
| `is_postgres` | `self`   | `bool`         | Determine whether the dialect is PostgreSQL. |
| `is_sqlite`   | `self`   | `bool`         | Determine whether the dialect is SQLite.     |
| `is_mysql`    | `self`   | `bool`         | Determine whether the dialect is MySQL.      |

The methods must be:

- Public.
- Allocation-free.
- Constant functions.
- Annotated with `#[must_use]` where appropriate.
- Documented with concise behavioral descriptions.

The canonical string accessor must use the approved name `as_str`.

Alternative accessors such as `name` and `as_name` are excluded to avoid redundant public APIs.

A method or constant returning all supported dialect identities is not required within the initial implementation scope.

### String Parsing

The dialect representation must implement `std::str::FromStr`.

Parsing accepts canonical identifiers and explicitly supported aliases.

| Dialect    | Canonical Input | Additional Aliases |
| ---------- | --------------- | ------------------ |
| PostgreSQL | `postgres`      | `postgresql`, `pg` |
| SQLite     | `sqlite`        | `sqlite3`          |
| MySQL      | `mysql`         | None               |

String parsing follows these rules:

- Accept canonical dialect identifiers.
- Accept explicitly supported aliases.
- Perform ASCII case-insensitive comparison.
- Ignore leading and trailing whitespace.
- Reject empty input.
- Reject whitespace-only input.
- Reject unsupported dialect identifiers.
- Reject unsupported aliases.
- Preserve the distinction between textual identifiers and database connection URLs.

Parsing should avoid unnecessary heap allocation.

The following examples illustrate the expected behavior:

| Input                  | Result        |
| ---------------------- | ------------- |
| `postgres`             | `Postgres`    |
| `postgresql`           | `Postgres`    |
| `pg`                   | `Postgres`    |
| `POSTGRESQL`           | `Postgres`    |
| `SQLite`               | `Sqlite`      |
| `sqlite3`              | `Sqlite`      |
| `MySQL`                | `MySql`       |
| `oracle`               | Parsing error |
| `mariadb`              | Parsing error |
| Empty string           | Parsing error |
| Whitespace-only string | Parsing error |

Parsing aliases must not affect canonical output.

For example, parsing `postgresql` produces the `Postgres` dialect, whose canonical representation remains `postgres`.

Additional parsing aliases must be introduced intentionally rather than through unrestricted string normalization.

### Parsing Error Representation

Unsupported textual dialect identifiers must produce an error named `ParseDialectError`.

The parsing error belongs to the dialect capability and is defined alongside the dialect enumeration.

The initial error representation is a unit struct because the parsing operation exposes a single failure category: unsupported dialect input.

The error representation must:

- Require no heap allocation.
- Require no external dependencies.
- Provide a meaningful human-readable error message.
- Implement `std::fmt::Display` manually.
- Implement `std::error::Error` manually.
- Avoid retaining arbitrary input strings.
- Avoid unintentionally exposing potentially sensitive input.

The error does not have an underlying error source because unsupported input is the direct cause of the failure.

A generalized Core error type is not required for dialect parsing.

The exact diagnostic message and any additional error trait derivations must be confirmed before implementation.

### Derived Trait Implementations

The `Dialect` enumeration must derive the following standard-library traits.

| Trait       | Responsibility                                      |
| ----------- | --------------------------------------------------- |
| `Debug`     | Provide developer-facing diagnostic representation. |
| `Clone`     | Support explicit duplication.                       |
| `Copy`      | Provide lightweight copyable value semantics.       |
| `PartialEq` | Support equality comparison.                        |
| `Eq`        | Establish complete equality semantics.              |
| `Hash`      | Support hashed collections.                         |

Equality and hashing must reflect dialect identity.

The diagnostic representation provided through `Debug` is distinct from the canonical textual representation.

Consumers requiring stable textual identifiers must use `as_str` or `Display` rather than relying on `Debug` formatting.

### Manual Trait Implementations

The following standard-library traits must be implemented manually.

| Trait               | Responsibility                               |
| ------------------- | -------------------------------------------- |
| `std::fmt::Display` | Format the canonical dialect identifier.     |
| `std::str::FromStr` | Parse supported textual dialect identifiers. |

The `Display` implementation must produce the same canonical representation as `as_str`.

The `FromStr` implementation must use `ParseDialectError` as its associated error type.

The following round-trip contract must hold for every supported dialect:

Converting a dialect to its canonical string and subsequently parsing that string must produce the original dialect identity.

### Excluded Trait Implementations

The following trait implementations are excluded from the initial representation.

| Trait             | Reason                                                            |
| ----------------- | ----------------------------------------------------------------- |
| `Default`         | Consumers must explicitly select their intended dialect.          |
| `PartialOrd`      | SQL dialect identities have no meaningful natural ordering.       |
| `Ord`             | SQL dialect identities have no meaningful total ordering.         |
| `AsRef<str>`      | The explicit `as_str` accessor is sufficient for the initial API. |
| `TryFrom<&str>`   | String parsing is provided through `FromStr`.                     |
| `TryFrom<String>` | Additional conversion APIs are unnecessary initially.             |

Additional trait implementations may be introduced when justified by concrete consumer requirements.

### Public API Exposure

The dialect module and its intentional public types must be accessible through explicit module-level access and crate-root re-exports.

The approved public access paths are:

| Public Item         | Access Path                             |
| ------------------- | --------------------------------------- |
| Dialect enumeration | `qyra_core::Dialect`                    |
| Dialect enumeration | `qyra_core::dialect::Dialect`           |
| Parsing error       | `qyra_core::ParseDialectError`          |
| Parsing error       | `qyra_core::dialect::ParseDialectError` |

Crate-root re-exports must be explicit.

Wildcard re-exports must not be introduced.

Internal parsing helpers and implementation details must remain private unless an approved consumer requirement justifies broader visibility.

### Architectural Integration

The dialect representation provides a shared identity consumed by other Qyra capabilities and components.

```mermaid
graph TD
    INCANT[qyra-incant]
    PG[qyra-pg]
    SQLITE[qyra-sqlite]
    MYSQL[qyra-mysql]
    STATEMENT[Compiled Statement]
    EXECUTION[Future Execution Contracts]
    DIALECT[Core Dialect Representation]

    INCANT --> DIALECT
    PG --> DIALECT
    SQLITE --> DIALECT
    MYSQL --> DIALECT
    STATEMENT --> DIALECT
    EXECUTION --> DIALECT
```

Arrows represent dependencies on the shared dialect representation.

The dialect representation must remain independent of all consuming components.

Database value representation does not require a dependency on dialect identity.

Dialect-specific behavior must not be introduced into the shared enumeration solely for consumer convenience.

### Dependency Constraints

The dialect capability must:

- Depend only on the Rust standard library.
- Introduce no external dependencies.
- Introduce no dependencies on other Qyra crates.
- Introduce no mandatory asynchronous runtime.
- Contain no unsafe code.

These constraints follow the architectural boundaries established in ADR-0007.

### Documentation Requirements

The dialect capability must include:

- Concise module-level documentation.
- Documentation for the dialect enumeration.
- Documentation for each supported variant.
- Documentation for the canonical string accessor.
- Documentation for dialect predicate methods.
- Documentation for parsing behavior and supported aliases.
- Documentation for the parsing error.
- Usage examples where applicable.

Documentation examples should demonstrate:

- Explicit dialect selection.
- Dialect identity comparison.
- Canonical string conversion.
- Dialect predicate methods.
- Successful string parsing.
- Parsing failure handling.

Executable documentation examples should be provided whenever practical.

### Verification Requirements

The dialect representation must include applicable unit tests and documentation tests.

The following behaviors must be verified:

| Verification             | Expected Behavior                                                           |
| ------------------------ | --------------------------------------------------------------------------- |
| Dialect identity         | All initial dialects can be represented and distinguished.                  |
| Equality                 | Identical dialect identities compare equally.                               |
| Inequality               | Different dialect identities compare unequally.                             |
| Hashing                  | Equal dialect identities satisfy the equality and hashing contract.         |
| Canonical strings        | Every supported dialect produces its documented canonical identifier.       |
| Predicate methods        | Each predicate identifies only its corresponding dialect.                   |
| Display formatting       | Display output matches the canonical identifier.                            |
| Canonical parsing        | All canonical identifiers parse successfully.                               |
| Alias parsing            | All documented aliases parse successfully.                                  |
| Case-insensitive parsing | Supported identifiers parse regardless of ASCII letter case.                |
| Whitespace handling      | Leading and trailing whitespace is ignored.                                 |
| Unsupported input        | Unsupported identifiers produce a parsing error.                            |
| Empty input              | Empty and whitespace-only strings produce a parsing error.                  |
| Round-trip conversion    | Canonical string conversion followed by parsing preserves dialect identity. |
| Error formatting         | Parsing errors provide meaningful diagnostic information.                   |
| Sensitive input handling | Parsing errors do not retain or disclose arbitrary input strings.           |
| Dependency constraints   | The capability introduces no external or internal crate dependencies.       |

The implementation must comply with applicable workspace formatting, Rust, Clippy, Rustdoc, and minimum supported Rust version requirements.

### Requirements Traceability

This decision contributes to the following requirements established in PRD-0002.

| Requirement      | Contribution                                              |
| ---------------- | --------------------------------------------------------- |
| CORE-FR-001      | Shared SQL dialect identification.                        |
| CORE-FR-009      | Dialect identity required by compiled statements.         |
| CORE-FR-010      | Meaningful dialect parsing errors.                        |
| CORE-NFR-001     | Independence from other Qyra crates.                      |
| CORE-NFR-002     | Backend-independent representation.                       |
| CORE-NFR-003     | Zero external dependencies.                               |
| CORE-NFR-005–006 | Workspace lint compliance.                                |
| CORE-NFR-007–008 | Documentation and test coverage.                          |
| CORE-NFR-009     | Minimum supported Rust version compatibility.             |
| CORE-NFR-011     | Prohibition of unsafe code.                               |
| CORE-NFR-013     | Protection against unintended sensitive input disclosure. |
| CORE-NFR-014     | Consistent public API contracts.                          |
| CORE-NFR-015     | Meaningful error information.                             |
| CORE-NFR-016     | Allocation-free dialect representation and conversion.    |
| CORE-NFR-017     | Avoidance of premature dialect abstractions.              |

The primary acceptance criterion addressed by this decision is CORE-AC-001.

Additional applicable acceptance criteria must be verified during implementation and subsequent component integration.

## Alternatives Considered

### Exhaustive Enumeration

Represent dialect identities through an exhaustive enumeration.

This approach allows consumers to match every known dialect without a fallback branch.

However, introducing additional dialect variants may require downstream consumers to modify their exhaustive matches.

### Trait-Based Dialect Representation

Represent dialect identities through traits and concrete implementations.

This approach allows extensible dialect implementations but introduces additional abstraction, trait design considerations, and potential ownership complexity.

A trait-based representation is unnecessary when the current requirement is limited to dialect identification.

### Extensible Enumeration with Custom Identifiers

Represent built-in dialects through enumeration variants while allowing arbitrary custom dialect identifiers.

This approach supports external dialect extensions but introduces additional validation, ownership, equality, hashing, and compatibility requirements.

Custom dialect identities are not required within the initial Core Foundation scope.

### String-Based Dialect Representation

Represent dialect identities directly through strings.

This approach simplifies textual interoperability but provides weaker type safety and may permit inconsistent or unsupported identifiers throughout the toolkit.

### Non-Exhaustive Enumeration

Represent supported dialect identities through a non-exhaustive enumeration with unit variants.

Provide explicit canonical string conversion, controlled string parsing, and lightweight value semantics.

This approach satisfies current identification requirements while permitting future dialect expansion without introducing premature abstractions.

This alternative was selected.

## Consequences

### Positive

- Consistent SQL dialect identification across Qyra components.
- Strongly typed dialect identities.
- Lightweight and copyable value representation.
- No external dependency requirements.
- No mandatory runtime dependencies.
- Stable canonical textual identifiers.
- Controlled and ergonomic string parsing.
- Explicit dialect selection without implicit defaults.
- Meaningful parsing errors.
- Clear separation between dialect identity and dialect-specific behavior.
- Compatibility with compiled statement representation.
- Support for future dialect expansion.
- Consistent public API naming and exposure.

### Negative

- External consumers must handle non-exhaustive enumeration matching.
- Introducing new dialect identities requires changes to `qyra-core`.
- Arbitrary custom dialect identifiers are not supported.
- Canonical string representations introduce textual compatibility obligations.
- Supported parsing aliases must be maintained consistently.
- The unit parsing error intentionally provides limited diagnostic detail.
- Dialect identity alone cannot describe database-specific capabilities or server-version differences.
- Additional dialect behavior must be implemented within the appropriate consuming components.

## References

- [PRD-0001: Qyra](../prd/0001-qyra.md)
- [PRD-0002: Core](../prd/0002-core.md)
- [ADR-0002: Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)
- [ADR-0007: Establish Core Architectural Boundaries](0007-establish-core-architectural-boundaries.md)
- [Rust Enumerations](https://doc.rust-lang.org/reference/items/enumerations.html)
- [Rust Non-Exhaustive Attribute](https://doc.rust-lang.org/reference/attributes/type_system.html#the-non_exhaustive-attribute)
- [Rust FromStr Trait](https://doc.rust-lang.org/std/str/trait.FromStr.html)
- [Rust Display Trait](https://doc.rust-lang.org/std/fmt/trait.Display.html)
- [Rust Error Trait](https://doc.rust-lang.org/std/error/trait.Error.html)
- [Rust Hash Trait](https://doc.rust-lang.org/std/hash/trait.Hash.html)
