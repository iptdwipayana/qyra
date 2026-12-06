# ADR-0001: Adopt Modular Workspace

- **Status:** Accepted
- **Date:** 2026-12-06
- **Scope:** workspace
- **Related PRDs:** None
- **Related ADRs:** None

## Context

Qyra is intended to provide a comprehensive SQL toolkit encompassing query construction, object-relational mapping, schema migration, database connectivity, and command-line tooling.

These capabilities have distinct responsibilities, dependency requirements, and implementation concerns.

Organizing all capabilities within a single crate would increase coupling, complicate dependency management, and reduce the ability to use individual components independently.

A workspace architecture is required to maintain separation of concerns while providing a unified development and consumption experience.

## Decision

Qyra adopts a virtual Cargo workspace consisting of multiple independently usable crates.

The workspace contains the following members:

| Crate         | Responsibility                              |
| ------------- | ------------------------------------------- |
| `qyra`        | Unified SQL toolkit facade.                 |
| `qyra-core`   | Shared abstractions and foundational types. |
| `qyra-incant` | SQL query construction and compilation.     |
| `qyra-bind`   | Object-relational mapping.                  |
| `qyra-epoch`  | Database schema management and migration.   |
| `qyra-pg`     | PostgreSQL connectivity.                    |
| `qyra-sqlite` | SQLite connectivity.                        |
| `qyra-mysql`  | MySQL connectivity.                         |
| `qyra-cli`    | Standalone command-line interface.          |

All workspace members reside under the `crates/` directory.

The root `Cargo.toml` serves as a virtual workspace manifest and centralizes:

- Package metadata.
- Dependency declarations.
- Lint configurations.
- Build profiles.
- Workspace membership.

All workspace members follow synchronized versioning.

The `qyra` crate serves as the public facade, exposing toolkit components through Cargo feature flags.

The `qyra-cli` crate remains a standalone application and is not exposed through the facade.

## Alternatives Considered

### Monolithic Crate

Implement all capabilities within a single crate, using internal modules to separate responsibilities.

This approach simplifies initial package management but increases coupling and makes independent component usage more difficult.

### Independent Repositories

Maintain each component as a separate repository with its own development and release lifecycle.

This approach provides greater organizational independence but increases coordination overhead, dependency synchronization complexity, and maintenance costs.

### Modular Cargo Workspace

Maintain separate crates within a single repository and Cargo workspace.

This approach provides clear component boundaries while preserving centralized development, testing, documentation, and release management.

This alternative was selected.

## Consequences

### Positive

- Clear separation of concerns between components.
- Independent consumption of individual library crates.
- Centralized dependency and configuration management.
- Consistent formatting, linting, and testing conventions.
- Feature-based dependency selection.
- Simplified cross-component development.
- Coordinated versioning and release management.
- Improved maintainability and extensibility.

### Negative

- Additional crate manifests and package configuration.
- Increased complexity in managing inter-crate dependencies.
- Greater consideration required when defining shared abstractions.
- Architectural boundaries must be maintained consistently.
- Synchronized versioning requires coordinated releases across workspace members.

## References

- [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [Workspace Manifest](../../Cargo.toml)
- [Project README](../../README.md)
