//! # Qyra SQLite
//!
//! SQLite — the SQLite database driver of Qyra.
//!
//! This crate provides a structured, type-safe, and efficient
//! interface for interacting with embedded SQLite databases.
//!
//! It implements Qyra's foundational database contracts while
//! exposing SQLite-specific capabilities, storage classes, and
//! database configuration mechanisms.
//!
//! Unlike client-server database drivers, this crate interacts
//! directly with an embedded database engine without requiring
//! network communication or an external database server.
//!
//! ## Responsibilities
//!
//! - Manage SQLite database connections.
//! - Provide database configuration and initialization.
//! - Support file-based and in-memory databases.
//! - Manage database connection pooling.
//! - Execute parameterized SQL statements.
//! - Support prepared statement execution and caching.
//! - Encode Rust values into SQLite storage classes.
//! - Decode SQLite records into Rust values.
//! - Manage transactions and savepoints.
//! - Manage database configuration through PRAGMA statements.
//! - Coordinate blocking database operations.
//! - Provide SQLite-specific error handling.
//! - Provide safe abstractions over the SQLite native interface.
//!
//! ## Architecture
//!
//! This crate is organized around the following architectural
//! components:
//!
//! - **Configuration** — Database parameters and driver settings.
//! - **Connection** — SQLite connection initialization and
//!   lifecycle management.
//! - **Native** — Low-level SQLite native interface bindings
//!   and resource management.
//! - **Worker** — Coordination of blocking database operations
//!   outside asynchronous execution contexts.
//! - **Pool** — Connection pooling and resource management.
//! - **Statement** — Prepared statement management and execution.
//! - **Transaction** — Transaction and savepoint management.
//! - **Row** — Representation of returned database records.
//! - **Type** — SQLite storage classes and type affinities.
//! - **Codec** — Encoding and decoding of database values.
//! - **Pragma** — SQLite-specific database configuration.
//! - **Error** — SQLite-specific error representation.
//!
//! ## Design Principles
//!
//! - **Type safe** — Provide predictable Rust representations
//!   of SQLite values despite its dynamic typing model.
//! - **Embedded** — Operate without requiring an external
//!   database server or network communication.
//! - **Async compatible** — Isolate blocking database operations
//!   from asynchronous execution contexts.
//! - **Memory safe** — Encapsulate native database operations
//!   behind safe Rust abstractions.
//! - **Lightweight** — Minimize dependencies, allocations,
//!   and runtime overhead.
//! - **Concurrency aware** — Respect SQLite locking semantics,
//!   threading constraints, and concurrent access limitations.
//! - **Reliable** — Maintain predictable connection, transaction,
//!   and native resource lifecycle management.
//! - **Extensible** — Accommodate additional SQLite functions,
//!   extensions, and configuration capabilities.
//! - **Interoperable** — Implement Qyra's shared database contracts.
//!
//! ## SQLite Capabilities
//!
//! This driver is designed to accommodate the following
//! SQLite-specific capabilities:
//!
//! - File-based databases.
//! - In-memory databases.
//! - Prepared statements.
//! - Dynamic typing and type affinities.
//! - Transactions and savepoints.
//! - Write-ahead logging (WAL).
//! - Foreign key enforcement.
//! - PRAGMA configuration.
//! - JSON functions and JSONB support.
//! - User-defined SQL functions.
//! - Custom collations.
//! - Database backup operations.
//! - Loadable extensions.
//!
//! The availability of individual capabilities depends on the
//! SQLite version, build configuration, and enabled extensions.
//!
//! ## Ecosystem
//!
//! This driver integrates with the following Qyra components:
//!
//! - `qyra-core` — Foundational abstractions and shared types.
//! - `qyra-incant` — SQL query construction and compilation engine.
//! - `qyra-bind` — Object-relational mapping engine.
//! - `qyra-epoch` — Database migration engine.
//! - `qyra-cli` — Command-line interface.
//! - `qyra` — Unified SQL toolkit.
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
