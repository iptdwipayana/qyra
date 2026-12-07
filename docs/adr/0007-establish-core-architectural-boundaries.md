# ADR-0007: Establish Core Architectural Boundaries

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** core
- **Related PRDs:** [PRD-0001](../prd/0001-qyra.md), [PRD-0002](../prd/0002-core.md)
- **Related ADRs:** [ADR-0001](0001-adopt-modular-workspace.md), [ADR-0002](0002-establish-crate-dependency-boundaries.md), [ADR-0006](0006-establish-documentation-conventions.md)

## Context

Core serves as the foundational component of the Qyra SQL toolkit, providing shared types, representations, abstractions, and contracts consumed by other workspace components.

Although ADR-0002 establishes inter-crate dependency boundaries, additional architectural rules are required to govern the internal organization, public API exposure, dependency admission, and responsibility boundaries of `qyra-core`.

Without explicit boundaries, Core may accumulate unrelated functionality, backend-specific implementations, unnecessary dependencies, and premature abstractions.

PRD-0002 establishes two distinct development milestones:

- M02 — Core Foundation.
- M04 — Core Execution Contracts.

Core requires an architecture that accommodates both milestones while allowing foundational functionality to be developed independently of future execution contracts.

## Decision

Qyra adopts an incremental, capability-based architecture for `qyra-core`, with conceptual separation between foundational representations and execution contracts.

Core must remain independent, database-agnostic, runtime-neutral, dependency-light, and intentionally scoped.

### Architectural Principles

| Principle                | Definition                                                                           |
| ------------------------ | ------------------------------------------------------------------------------------ |
| Independence             | Core must not depend on other Qyra workspace crates.                                 |
| Database Neutrality      | Core must not contain concrete database-specific implementations.                    |
| Dependency Minimalism    | Core begins with zero external dependencies.                                         |
| Runtime Neutrality       | Shared abstractions must avoid mandatory coupling to an asynchronous runtime.        |
| Responsibility Isolation | Core contains only genuinely shared representations and contracts.                   |
| Memory Safety            | Unsafe code is prohibited within Core.                                               |
| Explicitness             | Ownership, conversions, behavior, and API contracts must remain predictable.         |
| Incremental Development  | Abstractions are introduced according to concrete requirements.                      |
| Encapsulation            | Implementation details remain private by default.                                    |
| Security                 | Sensitive database values must not be disclosed unintentionally.                     |
| Maintainability          | Implementations must remain clean, readable, documented, and independently testable. |

### Conceptual Architectural Layers

Core consists of two conceptual architectural layers.

#### Foundational Representation Layer

The foundational representation layer provides the shared representations required by SQL query construction and compilation.

Its responsibilities include:

- SQL dialect identification.
- Logical database type representation.
- Database value representation.
- Typed and untyped SQL NULL representation.
- Ordered bind parameter representation.
- Compiled SQL statement representation.
- Applicable foundational errors.

This layer corresponds to M02.

#### Execution Contract Layer

The execution contract layer provides shared contracts required by database connectivity and execution.

Its responsibilities include:

- Shared database abstractions.
- Connection lifecycle contracts.
- Asynchronous statement execution contracts.
- Transaction lifecycle contracts.
- Database row abstractions.
- Column metadata abstractions.
- Database value encoding and decoding contracts.
- Statement execution result abstractions.
- Prepared statement contracts.

This layer corresponds to M04.

### Layer Dependency Direction

```mermaid
flowchart TD
    CONSUMERS[Consuming Qyra Components]
    EXECUTION[Execution Contract Layer - M04]
    FOUNDATION[Foundational Representation Layer - M02]
    STD[Rust Standard Library]

    CONSUMERS --> FOUNDATION
    CONSUMERS --> EXECUTION
    EXECUTION --> FOUNDATION
    EXECUTION --> STD
    FOUNDATION --> STD
```

Arrows represent permitted conceptual dependencies.

The execution contract layer may depend on foundational representations.

The foundational representation layer must not depend on execution contracts.

These layers define architectural responsibilities rather than mandatory physical directory hierarchies.

Execution contract implementation remains deferred until M04.

### Responsibility Boundaries

Core owns shared database representations and contracts.

The following responsibilities must remain within their designated components:

| Responsibility                             | Owning Component |
| ------------------------------------------ | ---------------- |
| SQL dialect identification                 | `qyra-core`      |
| Logical database types                     | `qyra-core`      |
| Shared database values                     | `qyra-core`      |
| Bind parameter representation              | `qyra-core`      |
| Compiled statement representation          | `qyra-core`      |
| Shared database execution contracts        | `qyra-core`      |
| SQL abstract syntax tree                   | `qyra-incant`    |
| SQL operators, expressions, and conditions | `qyra-incant`    |
| SQL identifier construction and quoting    | `qyra-incant`    |
| SQL placeholder generation                 | `qyra-incant`    |
| SQL dialect compilation                    | `qyra-incant`    |
| Backend-specific SQL type compilation      | `qyra-incant`    |
| Entity mapping and persistence             | `qyra-bind`      |
| Migration lifecycle and schema management  | `qyra-epoch`     |
| Backend-specific protocol type mapping     | Database drivers |
| Concrete database execution                | Database drivers |
| Network communication and authentication   | Database drivers |
| Backend-specific encoding and decoding     | Database drivers |
| Feature orchestration                      | `qyra`           |
| Command-line operations                    | `qyra-cli`       |

An abstraction must not be introduced into Core solely because it is used by multiple modules.

Its inclusion must be justified by shared component requirements, architectural responsibilities, or cross-component contracts.

### Module Organization

Core adopts an incremental, capability-based module organization strategy.

Modules are organized according to cohesive responsibilities rather than arbitrary technical classifications or mandatory architectural directory layers.

The following rules apply:

- Begin with a simple module structure.
- Organize modules around logical capabilities.
- Introduce submodules when a capability becomes sufficiently complex.
- Avoid unnecessary directory nesting.
- Maintain clear ownership of implementation details.
- Preserve conceptual architectural boundaries regardless of physical organization.
- Avoid unnecessary restructuring of public APIs when internal modules evolve.

Conceptual architectural layers do not require corresponding directory names.

Exact filenames, module names, and internal directory structures must be reviewed and approved before implementation.

### Public API Exposure

Core adopts explicit crate-root re-exports alongside intentional module-level access.

Public APIs must expose only types, functions, methods, traits, and contracts intended for consumption.

The following rules apply:

- Keep implementation details private by default.
- Use the narrowest visibility appropriate to an item.
- Expose public modules when module-level access provides meaningful organization.
- Provide explicit crate-root re-exports for commonly consumed public items.
- Avoid wildcard re-exports.
- Avoid exposing internal implementation details for convenience.
- Introduce a prelude only when concrete consumer requirements justify it.
- Document intentional public APIs from their initial implementation.

Visibility must reflect the intended ownership and accessibility of each item.

| Visibility   | Intended Usage                                                  |
| ------------ | --------------------------------------------------------------- |
| Private      | Internal implementation details.                                |
| `pub(super)` | Items shared with the parent module.                            |
| `pub(crate)` | Items shared internally within Core.                            |
| `pub`        | Intentional consumer-facing APIs, subject to module visibility. |

Public API exposure must remain consistent with approved naming and architectural conventions.

### Internal Dependency Direction

Foundational capabilities should maintain explicit, acyclic conceptual dependency relationships.

The initial intended relationships are:

```mermaid
graph TD
    STATEMENT[Compiled Statement]
    DIALECT[Dialect Identification]
    PARAMETER[Bind Parameters]
    VALUE[Database Value]
    TYPE[Logical Database Type]

    STATEMENT --> DIALECT
    STATEMENT --> PARAMETER
    PARAMETER --> VALUE
    VALUE --> TYPE
```

Arrows represent a consuming capability's dependency on another capability.

These relationships describe the intended conceptual architecture rather than finalized Rust module dependencies.

Foundational errors should be associated with the capabilities that produce them.

Specific implementations may introduce additional justified dependencies provided they preserve architectural boundaries and avoid unnecessary coupling.

### Dependency Admission Policy

Core begins with zero external dependencies.

Introducing an external dependency requires explicit review and approval.

A proposed dependency must:

- Address an approved product or component requirement.
- Preserve Core's architectural boundaries.
- Comply with the declared minimum supported Rust version.
- Maintain compatibility with the workspace licensing policy.
- Avoid unnecessary asynchronous runtime coupling.
- Demonstrate acceptable security and maintenance characteristics.
- Provide sufficient benefit relative to its complexity and transitive dependencies.

Optional dependencies should be feature-gated where appropriate.

Mandatory external dependencies must not be introduced solely to eliminate minor implementation boilerplate.

Specialized functionality should utilize suitable existing libraries when approved rather than introducing unrelated custom implementations into Core.

### Memory Safety

Unsafe code is prohibited within `qyra-core`.

Core must not override the workspace unsafe-code lint to permit unsafe implementations.

Backend-specific operations requiring unsafe code must remain within their responsible components and follow the applicable workspace safety requirements.

### Incremental Abstraction Development

Core abstractions must be introduced according to concrete requirements established by their consuming components.

The following rules apply:

- Implement only approved capabilities.
- Avoid speculative traits and generalized abstractions.
- Avoid introducing unused public APIs.
- Introduce error types alongside the operations that require them.
- Defer execution contract design until M04.
- Reevaluate abstractions when concrete integration requirements become available.

Future extensibility must not introduce unnecessary complexity into the initial foundation.

### Naming and Implementation Approval

Module organization and public API naming must be established before implementation.

The following identifiers require review and approval where applicable:

- Source filenames.
- Module names.
- Struct names.
- Enum names and variants.
- Trait names.
- Function names.
- Method names.
- Public fields.
- Type aliases.
- Constants.
- Error types and variants.

Implementation must follow the approved naming conventions and remain consistent with the actual repository state.

Changes to previously approved names must be reviewed before subsequent implementation proceeds.

### Architectural Enforcement

Architectural compliance is verified through automated checks and architectural review.

| Boundary                           | Verification Mechanism                                       |
| ---------------------------------- | ------------------------------------------------------------ |
| Internal crate independence        | Cargo manifest and dependency inspection.                    |
| Initial zero-dependency constraint | Cargo dependency tree inspection.                            |
| Database neutrality                | Architectural and implementation review.                     |
| Runtime neutrality                 | Dependency and public API review.                            |
| Memory safety                      | Workspace Rust lints and Core-specific architectural policy. |
| Public API documentation           | Rustdoc generation and documentation review.                 |
| Code quality                       | Workspace formatting and Clippy verification.                |
| Behavioral correctness             | Applicable unit and documentation tests.                     |
| MSRV compatibility                 | Workspace continuous integration.                            |
| Sensitive value protection         | Diagnostic behavior review and applicable tests.             |
| Responsibility boundaries          | Architectural review.                                        |
| Requirements traceability          | PRD acceptance criteria.                                     |

Architectural rules that cannot be fully enforced through automated tooling must remain subject to explicit review.

### Decision Scope

This ADR establishes Core's architectural principles, internal responsibility boundaries, module organization strategy, public API exposure, and dependency admission policy.

The following decisions remain outside its scope:

- Exact SQL dialect representations and methods.
- Exact logical database types.
- Exact database value variants.
- Concrete NULL representation.
- Bind parameter collection design.
- Compiled statement construction and access APIs.
- Error type organization and concrete variants.
- Asynchronous execution trait design.
- Connection and transaction lifecycle implementations.

These decisions must be established through subsequent architectural discussions before their corresponding implementations.

## Alternatives Considered

### Unrestricted Foundational Crate

Allow Core to contain any functionality shared by multiple workspace components.

This approach simplifies initial code placement but risks turning Core into a general-purpose utility crate with unclear responsibilities and excessive coupling.

### Strict Physical Layer Separation

Organize foundational representations and execution contracts into mandatory directory hierarchies from the beginning.

This approach makes architectural layers visible in the filesystem but introduces unnecessary nesting and structural complexity before the corresponding capabilities require it.

### Strictly Flat Module Organization

Maintain all Core capabilities as individual top-level modules without allowing capability-specific submodule organization.

This approach simplifies initial navigation but may become restrictive as individual capabilities grow in complexity.

### Incremental Capability-Based Architecture

Maintain conceptual architectural layers while organizing source modules around individual capabilities.

Introduce submodules only when concrete implementation complexity justifies them.

This approach preserves architectural clarity, incremental development, and structural flexibility without imposing unnecessary initial complexity.

This alternative was selected.

## Consequences

### Positive

- Clear and enforceable foundational responsibilities.
- Independence from other workspace components.
- Reduced risk of backend-specific implementation leakage.
- Minimal initial dependency footprint.
- Runtime-neutral shared abstractions.
- Clear separation between foundational representations and execution contracts.
- Flexible module organization that evolves with implementation complexity.
- Intentional and documented public API exposure.
- Reduced risk of premature abstractions.
- Improved maintainability and independent testability.
- Consistency with approved product requirements and architectural decisions.

### Negative

- Shared abstractions require careful responsibility and ownership evaluation.
- Architectural review is required before introducing external dependencies.
- Public API exposure requires deliberate visibility and re-export decisions.
- Incremental module organization may require internal restructuring as capabilities grow.
- Some architectural constraints cannot be enforced entirely through automated tooling.
- Deferred execution contracts may require refinement of foundational abstractions during integration.
- Strict responsibility boundaries may increase coordination between component development phases.

## References

- [PRD-0001: Qyra](../prd/0001-qyra.md)
- [PRD-0002: Core](../prd/0002-core.md)
- [ADR-0001: Adopt Modular Workspace](0001-adopt-modular-workspace.md)
- [ADR-0002: Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)
- [ADR-0006: Establish Documentation Conventions](0006-establish-documentation-conventions.md)
- [Documentation Guidelines](../README.md)
- [Core Manifest](../../crates/qyra-core/Cargo.toml)
- [Workspace Manifest](../../Cargo.toml)
- [Rust Visibility and Privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
