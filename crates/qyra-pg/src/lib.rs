//! # Qyra PostgreSQL
//!
//! PostgreSQL — the PostgreSQL database driver of Qyra.
//!
//! This crate provides a structured, type-safe, and asynchronous
//! interface for communicating with PostgreSQL databases.
//!
//! It implements Qyra's foundational database contracts while
//! exposing PostgreSQL-specific capabilities, data types, and
//! protocol behavior.
//!
//! ## Responsibilities
//!
//! - Manage PostgreSQL database connections.
//! - Provide connection configuration and authentication.
//! - Manage database connection pooling.
//! - Execute parameterized SQL statements.
//! - Support prepared statement execution and caching.
//! - Encode Rust values into PostgreSQL data types.
//! - Decode PostgreSQL records into Rust values.
//! - Manage transactions and savepoints.
//! - Provide PostgreSQL-specific error handling.
//! - Implement PostgreSQL wire protocol communication.
//!
//! ## Architecture
//!
//! This crate is organized around the following architectural
//! components:
//!
//! - **Configuration** — Connection parameters and driver settings.
//! - **Connection** — PostgreSQL connection establishment and
//!   lifecycle management.
//! - **Protocol** — PostgreSQL wire protocol communication.
//! - **Authentication** — Database authentication mechanisms.
//! - **Pool** — Connection pooling and resource management.
//! - **Statement** — Prepared statement management and execution.
//! - **Transaction** — Transaction and savepoint management.
//! - **Row** — Representation of returned database records.
//! - **Type** — PostgreSQL data type definitions and metadata.
//! - **Codec** — Encoding and decoding of database values.
//! - **Error** — PostgreSQL-specific error representation.
//!
//! ## Design Principles
//!
//! - **Type safe** — Leverage Rust's type system for database
//!   value representation and conversion.
//! - **Asynchronous** — Enable non-blocking database communication.
//! - **Protocol aware** — Respect PostgreSQL protocol semantics
//!   and database-specific behavior.
//! - **Secure** — Prioritize secure authentication, encrypted
//!   communication, and parameterized statement execution.
//! - **Efficient** — Minimize allocations, network round trips,
//!   and unnecessary data conversions.
//! - **Reliable** — Maintain predictable connection, transaction,
//!   and resource lifecycle management.
//! - **Extensible** — Accommodate additional PostgreSQL data types,
//!   extensions, and protocol capabilities.
//! - **Interoperable** — Implement Qyra's shared database contracts.
//!
//! ## PostgreSQL Capabilities
//!
//! This driver is designed to accommodate the following
//! PostgreSQL-specific capabilities:
//!
//! - Simple and extended query protocols.
//! - Prepared statements.
//! - Binary and text data formats.
//! - Transactions and savepoints.
//! - Array and composite data types.
//! - JSON and JSONB data types.
//! - UUID data types.
//! - Enumerated and custom data types.
//! - COPY operations.
//! - LISTEN and NOTIFY operations.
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
