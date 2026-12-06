//! # Qyra MySQL
//!
//! MySQL — the MySQL database driver of Qyra.
//!
//! This crate provides a structured, type-safe, and asynchronous
//! interface for communicating with MySQL databases.
//!
//! It implements Qyra's foundational database contracts while
//! exposing MySQL-specific capabilities, data types, and
//! protocol behavior.
//!
//! ## Responsibilities
//!
//! - Manage MySQL database connections.
//! - Provide connection configuration and authentication.
//! - Manage database connection pooling.
//! - Execute parameterized SQL statements.
//! - Support prepared statement execution and caching.
//! - Encode Rust values into MySQL data types.
//! - Decode MySQL records into Rust values.
//! - Manage transactions and savepoints.
//! - Manage character sets and collation information.
//! - Provide MySQL-specific error handling.
//! - Implement MySQL client-server protocol communication.
//!
//! ## Architecture
//!
//! This crate is organized around the following architectural
//! components:
//!
//! - **Configuration** — Connection parameters and driver settings.
//! - **Connection** — MySQL connection establishment and
//!   lifecycle management.
//! - **Protocol** — MySQL client-server protocol communication.
//! - **Authentication** — Database authentication mechanisms
//!   and authentication plugin negotiation.
//! - **Pool** — Connection pooling and resource management.
//! - **Statement** — Prepared statement management and execution.
//! - **Transaction** — Transaction and savepoint management.
//! - **Row** — Representation of returned database records.
//! - **Type** — MySQL data type definitions and metadata.
//! - **Codec** — Encoding and decoding of database values.
//! - **Charset** — Character set and collation management.
//! - **Error** — MySQL-specific error representation.
//!
//! ## Design Principles
//!
//! - **Type safe** — Leverage Rust's type system for database
//!   value representation and conversion.
//! - **Asynchronous** — Enable non-blocking database communication.
//! - **Protocol aware** — Respect MySQL protocol semantics
//!   and database-specific behavior.
//! - **Secure** — Prioritize secure authentication, encrypted
//!   communication, and parameterized statement execution.
//! - **Efficient** — Minimize allocations, network round trips,
//!   and unnecessary data conversions.
//! - **Reliable** — Maintain predictable connection, transaction,
//!   and resource lifecycle management.
//! - **Extensible** — Accommodate additional MySQL data types,
//!   authentication mechanisms, and protocol capabilities.
//! - **Interoperable** — Implement Qyra's shared database contracts.
//!
//! ## MySQL Capabilities
//!
//! This driver is designed to accommodate the following
//! MySQL-specific capabilities:
//!
//! - Text and binary query protocols.
//! - Server-side prepared statements.
//! - Transactions and savepoints.
//! - Signed and unsigned numeric data types.
//! - JSON data types.
//! - ENUM and SET data types.
//! - Spatial data types.
//! - Character sets and collations.
//! - Multiple result sets.
//! - Authentication plugin negotiation.
//! - TLS-encrypted connections.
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
