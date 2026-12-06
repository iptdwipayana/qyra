# Qyra

**Conjure queries. Bind entities. Evolve schemas.**

A modular, type-safe, and database-agnostic SQL toolkit for Rust.

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![Version](https://img.shields.io/badge/version-0.1.0-blue)
![Status](https://img.shields.io/badge/status-in%20development-yellow)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

## Overview

Qyra is a Rust SQL toolkit designed to provide a unified experience for database interaction, combining query construction, object-relational mapping, schema migration, and database connectivity within a modular ecosystem.

Qyra aims to balance expressive APIs, compile-time guarantees where practical, performance, and architectural simplicity without sacrificing flexibility or control.

> [!NOTE]
> **Development status:** Qyra is currently in early development. Its public APIs, internal architecture, and feature set are subject to change. Database functionality is not yet available.

## Philosophy

Qyra is built around the following principles:

- **Modularity** — independently usable components with clearly defined responsibilities.
- **Type safety** — leverage Rust's type system to prevent invalid operations wherever practical.
- **Database agnosticism** — consistent abstractions across supported database engines.
- **Composability** — construct complex operations from reusable building blocks.
- **Explicitness** — predictable behavior without unnecessary hidden abstractions.
- **Performance** — prioritize efficient execution and minimize unnecessary overhead.
- **Extensibility** — accommodate new database engines, SQL dialects, and capabilities.

## Ecosystem

Qyra is organized as a collection of independent crates, unified through the `qyra` facade.

| Crate         | Description                                                                  |
| ------------- | ---------------------------------------------------------------------------- |
| `qyra`        | Unified SQL toolkit and public facade.                                       |
| `qyra-core`   | Shared abstractions, contracts, and foundational types.                      |
| `qyra-incant` | SQL abstract syntax tree, query construction, and dialect-aware compilation. |
| `qyra-bind`   | Object-relational mapping, entity management, and relationships.             |
| `qyra-epoch`  | Database schema management and migration engine.                             |
| `qyra-pg`     | PostgreSQL database driver.                                                  |
| `qyra-sqlite` | SQLite database driver.                                                      |
| `qyra-mysql`  | MySQL database driver.                                                       |
| `qyra-cli`    | Standalone command-line interface.                                           |

Each library crate is designed to be independently usable. The `qyra` facade provides convenient access to the ecosystem through optional Cargo features.

The command-line interface remains a separate application and is not exposed through the library facade.

## Capabilities

The following capabilities represent Qyra's intended feature set.

### Incant — Query Construction

- Structured SQL abstract syntax tree.
- Fluent and composable query construction.
- Dialect-aware SQL compilation.
- Parameterized statements.
- Data manipulation and definition statements.
- Subqueries, joins, expressions, and functions.

### Bind — Object-Relational Mapping

- Entity and model definitions.
- Database record mapping.
- Entity-aware query construction.
- Relationship management.
- CRUD operations.
- Transaction-aware persistence.
- Pagination.

### Epoch — Schema Evolution

- Versioned database migrations.
- Forward and reverse migrations.
- Schema definition and management.
- Migration history and checksums.
- Migration planning and execution.
- Concurrent migration protection.

### Database Connectivity

- Database connections.
- Parameterized query execution.
- Prepared statements.
- Transaction management.
- Database value encoding and decoding.
- Connection pooling.

### Command-Line Interface

- Project initialization.
- Database management.
- Migration management.
- Schema inspection.
- Entity generation.
- SQL query execution.

## Database Support

| Database   | Driver        | Status  |
| ---------- | ------------- | ------- |
| PostgreSQL | `qyra-pg`     | Planned |
| SQLite     | `qyra-sqlite` | Planned |
| MySQL      | `qyra-mysql`  | Planned |

Additional database engines may be supported in the future.

## Feature Flags

Qyra uses Cargo feature flags to allow applications to enable only the components they require.

No optional features are enabled by default.

| Feature   | Description                                          |
| --------- | ---------------------------------------------------- |
| `incant`  | SQL query construction.                              |
| `bind`    | Object-relational mapping; enables `incant`.         |
| `epoch`   | Schema management and migrations; enables `incant`.  |
| `pg`      | PostgreSQL driver.                                   |
| `sqlite`  | SQLite driver.                                       |
| `mysql`   | MySQL driver.                                        |
| `toolkit` | Enables `incant`, `bind`, and `epoch`.               |
| `drivers` | Enables all database drivers.                        |
| `full`    | Enables all toolkit components and database drivers. |

The foundational `qyra-core` crate is always enabled.

### Local Usage

Qyra is not currently published to crates.io.

During development, Qyra can be included as a local path dependency:

```toml
[dependencies]
qyra = { path = "../qyra/crates/qyra", features = ["incant", "pg"] }
```

To enable all components:

```toml
[dependencies]
qyra = { path = "../qyra/crates/qyra", features = ["full"] }
```

Individual components can also be included directly:

```toml
[dependencies]
qyra-incant = { path = "../qyra/crates/qyra-incant" }
```

These examples demonstrate dependency configuration. Functional database APIs are still under development.

## Architecture

Qyra follows a layered architecture with unidirectional dependencies.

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

    BIND --> INCANT
    BIND --> CORE

    EPOCH --> INCANT
    EPOCH --> CORE

    INCANT --> CORE

    PG --> CORE
    SQLITE --> CORE
    MYSQL --> CORE
```

The architecture separates SQL construction, database execution, object-relational mapping, and schema management.

Database drivers depend on shared execution abstractions rather than higher-level toolkit components.

## Workspace Structure

```text
qyra/
├── .cargo/
├── .github/
│   └── workflows/
├── crates/
│   ├── qyra/
│   ├── qyra-core/
│   ├── qyra-incant/
│   ├── qyra-bind/
│   ├── qyra-epoch/
│   ├── qyra-pg/
│   ├── qyra-sqlite/
│   └── qyra-mysql/
│
│   # Standalone application
│   └── qyra-cli/
│
├── docs/
├── Cargo.toml
├── Cargo.lock
├── clippy.toml
├── rustfmt.toml
├── rust-analyzer.toml
├── rust-toolchain.toml
├── LICENSE-MIT
├── LICENSE-APACHE
├── CHANGELOG.md
└── README.md
```

## Development

### Requirements

- Rust 1.85 or later.
- Rust Edition 2024.
- Cargo.
- Clippy.
- Rustfmt.

The repository uses the stable Rust toolchain for development and declares a minimum supported Rust version through workspace metadata.

### Cloning

```sh
git clone https://github.com/iptdwipayana/qyra
```

### Building

```sh
cargo build --workspace --all-features
```

### Checking

```sh
cargo check --workspace --all-targets --all-features
```

### Testing

```sh
cargo test --workspace --all-features
```

### Formatting

```sh
cargo fmt --all
```

### Linting

```sh
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

### Documentation

```sh
cargo doc --workspace --lib --all-features --no-deps --open
```

### Running the CLI

```sh
cargo run --package qyra-cli --bin qyra
```

### Installing the CLI Locally

```sh
cargo install --path crates/qyra-cli
```

## Development Commands

The workspace provides Cargo aliases for common development operations.

| Command             | Description                                 |
| ------------------- | ------------------------------------------- |
| `cargo c`           | Check all workspace targets and features.   |
| `cargo t`           | Run workspace tests.                        |
| `cargo lint`        | Run workspace Clippy checks.                |
| `cargo lint-strict` | Run Clippy with warnings treated as errors. |
| `cargo fmt-check`   | Verify source formatting.                   |
| `cargo doc-all`     | Generate library documentation.             |
| `cargo qyra`        | Run the command-line application.           |

## Roadmap

- [x] Initialize the Cargo workspace.
- [x] Establish crate boundaries and dependency hierarchy.
- [x] Configure workspace features.
- [x] Configure formatting, linting, and testing.
- [x] Configure continuous integration.
- [ ] Implement foundational types and abstractions.
- [ ] Implement the SQL abstract syntax tree.
- [ ] Implement query construction and dialect compilation.
- [ ] Implement PostgreSQL connectivity.
- [ ] Implement the migration engine.
- [ ] Implement object-relational mapping.
- [ ] Implement SQLite connectivity.
- [ ] Implement MySQL connectivity.
- [ ] Implement command-line functionality.
- [ ] Stabilize public APIs.
- [ ] Publish the initial release.

## Versioning

Qyra follows [Semantic Versioning](https://semver.org/).

During the `0.x` development phase, breaking changes may occur between minor versions.

All notable changes are documented in [CHANGELOG.md](CHANGELOG.md).

## Contributing

Contributions, suggestions, bug reports, and architectural discussions are welcome.

Before submitting changes, ensure that the workspace is properly formatted and passes its linting and testing requirements:

```sh
cargo fmt-check
cargo lint-strict
cargo t
```

Contributions should follow Qyra's architectural principles and maintain clear boundaries between crates.

## License

Qyra is licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.

Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in Qyra shall be dual-licensed under the same terms.

---

**Qyra — The art of database engineering.**
