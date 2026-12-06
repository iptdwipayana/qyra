# ADR-0002: Establish Crate Dependency Boundaries

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** workspace
- **Related PRDs:** None
- **Related ADRs:** [ADR-0001](0001-adopt-modular-workspace.md)

## Context

Qyra adopts a modular Cargo workspace consisting of independently usable crates with distinct responsibilities.

Although the workspace establishes organizational boundaries, explicit dependency rules are necessary to prevent circular dependencies, excessive coupling, duplicated abstractions, and leakage of implementation details between components.

Higher-level components require shared database abstractions, while database drivers must remain independent of query construction, object-relational mapping, and migration functionality.

A consistent dependency hierarchy is required to preserve modularity and maintainability as the ecosystem evolves.

## Decision

Qyra adopts a layered, unidirectional dependency architecture with `qyra-core` as its foundational crate.

Workspace crates must adhere to their designated responsibilities and permitted dependency relationships.

### Dependency Hierarchy

```mermaid
graph TD
    CLI[qyra-cli] --> QYRA[qyra]

    QYRA --> CORE[qyra-core]
    QYRA --> INCANT[qyra-incant]
    QYRA --> BIND[qyra-bind]
    QYRA --> EPOCH[qyra-epoch]
    QYRA --> PG[qyra-pg]
    QYRA --> SQLITE[qyra-sqlite]
    QYRA --> MYSQL[qyra-mysql]

    BIND --> CORE
    BIND --> INCANT

    EPOCH --> CORE
    EPOCH --> INCANT

    INCANT --> CORE

    PG --> CORE
    SQLITE --> CORE
    MYSQL --> CORE
```

Arrows represent direct dependencies from a consuming crate to its dependency.

### Permitted Internal Dependencies

| Crate         | Permitted Dependencies       |
| ------------- | ---------------------------- |
| `qyra-core`   | None                         |
| `qyra-incant` | `qyra-core`                  |
| `qyra-bind`   | `qyra-core`, `qyra-incant`   |
| `qyra-epoch`  | `qyra-core`, `qyra-incant`   |
| `qyra-pg`     | `qyra-core`                  |
| `qyra-sqlite` | `qyra-core`                  |
| `qyra-mysql`  | `qyra-core`                  |
| `qyra`        | All workspace library crates |
| `qyra-cli`    | `qyra`                       |

These restrictions apply to internal workspace dependencies. External dependencies are evaluated separately according to component requirements.

### Foundational Layer

The `qyra-core` crate provides shared abstractions, contracts, and foundational types required by other workspace components.

It must:

- Remain independent of other workspace crates.
- Avoid backend-specific implementation details.
- Contain only genuinely shared abstractions.
- Avoid responsibilities belonging to higher-level components.
- Minimize unnecessary external dependencies.

### Query Construction Layer

The `qyra-incant` crate provides SQL abstract syntax trees, query construction, and dialect-aware SQL compilation.

It must:

- Depend only on shared foundational abstractions.
- Remain independent of database driver implementations.
- Separate SQL construction from database execution.
- Avoid embedding ORM or migration lifecycle responsibilities.

### Database Driver Layer

The `qyra-pg`, `qyra-sqlite`, and `qyra-mysql` crates provide backend-specific database connectivity and execution.

Each driver must:

- Implement applicable shared contracts defined by `qyra-core`.
- Encapsulate backend-specific implementation details.
- Remain independent of other database drivers.
- Remain independent of query construction, ORM, and migration components.

### Higher-Level Component Layer

The `qyra-bind` and `qyra-epoch` crates provide object
