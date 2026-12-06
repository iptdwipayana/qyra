//! # Qyra
//!
//! Qyra — a modular SQL toolkit for Rust.
//!
//! This crate provides a unified, type-safe, and extensible
//! interface for interacting with relational databases through
//! SQL query construction, object-relational mapping, database
//! schema migration, and database connectivity.
//!
//! Qyra brings independently developed components together under
//! a cohesive public API, enabling developers to adopt the entire
//! toolkit or selectively integrate individual components according
//! to their application requirements.
//!
//! ## Responsibilities
//!
//! - Provide a unified public API for the Qyra ecosystem.
//! - Re-export public interfaces from selected Qyra components.
//! - Coordinate feature-based component availability.
//! - Provide convenient access to database-specific drivers.
//! - Establish a consistent entry point for database operations.
//! - Maintain interoperability between ecosystem components.
//! - Provide common imports through a unified prelude.
//!
//! ## Ecosystem
//!
//! Qyra consists of independently usable components, each responsible
//! for a specific aspect of relational database interaction.
//!
//! ### Foundation
//!
//! - **Core (`qyra-core`)** — Foundational contracts, abstractions,
//!   shared types, and primitives used throughout the ecosystem.
//!
//! ### Engines
//!
//! - **Incant (`qyra-incant`)** — An AST-driven, dialect-aware
//!   SQL query construction and compilation engine.
//! - **Bind (`qyra-bind`)** — A type-safe object-relational mapping
//!   engine for entities, relationships, and persistence.
//! - **Epoch (`qyra-epoch`)** — A structured database migration
//!   engine for managing and versioning database schemas.
//!
//! ### Database Drivers
//!
//! - **PostgreSQL (`qyra-pg`)** — An asynchronous PostgreSQL
//!   database driver.
//! - **MySQL (`qyra-mysql`)** — An asynchronous MySQL
//!   database driver.
//! - **SQLite (`qyra-sqlite`)** — An embedded, async-compatible
//!   SQLite database driver.
//!
//! ### Development Tools
//!
//! - **CLI (`qyra-cli`)** — A standalone command-line interface
//!   for database management, migration orchestration, and
//!   development workflows.
//!
//! The command-line interface is distributed independently and
//! is not included in this crate's public API.
//!
//! ## Architecture
//!
//! Qyra follows a layered and modular architecture:
//!
//! - **Orchestration** — Provides a unified public interface and
//!   coordinates component availability.
//! - **Mapping** — Manages entities, relationships, and persistence.
//! - **Migration** — Manages database schema evolution and versioning.
//! - **Construction** — Represents and compiles structured SQL queries.
//! - **Connectivity** — Manages database connections, statement
//!   execution, transactions, and database-specific communication.
//! - **Foundation** — Defines shared contracts and primitives
//!   that enable interoperability between components.
//!
//! Each component maintains a clearly defined responsibility and
//! may be used independently of the unified toolkit.
//!
//! ## Design Principles
//!
//! - **Modular** — Compose applications using only the components
//!   required by their database interaction needs.
//! - **Type safe** — Leverage Rust's type system to enforce
//!   correctness and prevent invalid operations where possible.
//! - **Database agnostic** — Provide consistent abstractions
//!   across supported relational database engines.
//! - **Dialect aware** — Preserve database-specific capabilities,
//!   syntax, and behavior without unnecessary abstraction.
//! - **Composable** — Enable independent components to integrate
//!   through well-defined contracts and interfaces.
//! - **Explicit** — Favor transparent database operations and
//!   predictable behavior over hidden implementation details.
//! - **Asynchronous** — Provide async-compatible database
//!   interaction without imposing unnecessary runtime overhead.
//! - **Secure** — Promote parameterized SQL statements, secure
//!   database communication, and safe resource management.
//! - **Efficient** — Minimize unnecessary allocations, database
//!   round trips, dependencies, and runtime abstractions.
//! - **Extensible** — Accommodate additional database engines,
//!   SQL dialects, data types, and ecosystem components.
//! - **Interoperable** — Maintain consistent contracts across
//!   independently developed components.
//!
//! ## Supported Databases
//!
//! Qyra is designed to support the following relational databases:
//!
//! - PostgreSQL
//! - MySQL
//! - SQLite
//!
//! Database-specific functionality is provided through independently
//! selectable driver crates. The availability of individual features
//! depends on the capabilities of the selected database engine.
//!
//! ## Modularity
//!
//! Qyra is designed around opt-in functionality. Applications may
//! selectively enable query construction, object-relational mapping,
//! database migration, and database connectivity capabilities.
//!
//! This approach allows applications to minimize their dependency
//! footprint while retaining access to a consistent public API.
//!
//! Individual Qyra components may also be consumed directly without
//! depending on this orchestrator crate.
//!
//! ## Authors
//!
//! - Dwi Payana
//!
//! ## License
//!
//! Licensed under either of:
//!
//! - Apache License, Version 2.0.
//! - MIT License.
//!
//! At your option.

#[doc(inline)]
pub use qyra_core as core;

#[cfg(feature = "incant")]
#[doc(inline)]
pub use qyra_incant as incant;

#[cfg(feature = "bind")]
#[doc(inline)]
pub use qyra_bind as bind;

#[cfg(feature = "epoch")]
#[doc(inline)]
pub use qyra_epoch as epoch;

#[cfg(feature = "pg")]
#[doc(inline)]
pub use qyra_pg as pg;

#[cfg(feature = "mysql")]
#[doc(inline)]
pub use qyra_mysql as mysql;

#[cfg(feature = "sqlite")]
#[doc(inline)]
pub use qyra_sqlite as sqlite;
