//! # Qyra Incant
//!
//! Incant — the SQL query construction engine of Qyra.
//!
//! This crate provides a structured, type-safe, and dialect-aware
//! approach to constructing and compiling SQL statements through
//! an Abstract Syntax Tree (AST).
//!
//! Incant separates query construction from SQL generation, enabling
//! applications to compose database-agnostic queries and compile
//! them into database-specific SQL statements with bound parameters.
//!
//! ## Responsibilities
//!
//! - Define the Abstract Syntax Tree (AST) for SQL statements.
//! - Provide composable query construction interfaces.
//! - Provide SQL expressions, operators, conditions, and functions.
//! - Provide query construction and compilation error types.
//! - Manage parameter binding and placeholder generation.
//! - Support nested queries and common table expressions (CTEs).
//! - Compile SQL statements according to database-specific dialects.
//!
//! ## Architecture
//!
//! Incant is organized around the following architectural components:
//!
//! - **AST** — Structured representation of SQL statements.
//! - **Expression** — Composable SQL expressions and predicates.
//! - **Dialect** — Database-specific SQL syntax and behavior.
//! - **Builder** — Fluent interfaces for constructing SQL statements.
//! - **Compiler** — Translation of AST nodes into executable SQL
//!   statements and their associated bound parameters.
//!
//! ## Design Principles
//!
//! - **AST-first** — Represent queries structurally rather than
//!   through direct string concatenation.
//! - **Type safe** — Leverage Rust's type system to prevent invalid
//!   query constructions where possible.
//! - **Composable** — Allow expressions and statements to be reused
//!   and combined independently.
//! - **Dialect aware** — Accommodate database-specific SQL syntax
//!   and capabilities.
//! - **Parameterized** — Separate SQL statements from bound values
//!   to mitigate SQL injection risks.
//! - **Execution independent** — Remain independent of database
//!   connections, connection pools, and asynchronous runtimes.
//! - **Extensible** — Accommodate additional SQL dialects,
//!   expressions, and statement types.
//!
//! ## Supported Dialects
//!
//! The intended database dialects are:
//!
//! - PostgreSQL
//! - MySQL
//! - SQLite
//!
//! ## Ecosystem
//!
//! Incant serves as the SQL construction foundation for:
//!
//! - `qyra-bind` — Object-relational mapper (ORM).
//! - `qyra-epoch` — Database migration engine.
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
