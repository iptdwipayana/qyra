//! # Qyra Core
//!
//! Core abstractions and shared types for the Qyra SQL toolkit.
//!
//! This crate provides the foundational contracts, interfaces, and
//! shared primitives used throughout the Qyra ecosystem, ensuring
//! consistency and interoperability between its components.
//!
//! ## Responsibilities
//!
//! - Define core traits and abstractions.
//! - Provide common data types and primitives.
//! - Establish database-agnostic contracts.
//! - Provide shared error types and result abstractions.
//! - Enable interoperability across Qyra crates.
//!
//! ## Ecosystem
//!
//! This crate serves as the foundation for the following components:
//!
//! - `qyra-incant` — SQL query builder.
//! - `qyra-bind` — Object-relational mapper (ORM).
//! - `qyra-epoch` — Database migration engine.
//! - `qyra-pg` — PostgreSQL driver.
//! - `qyra-mysql` — MySQL driver.
//! - `qyra-sqlite` — SQLite driver.
//!
//! ## Design Principles
//!
//! - **Database agnostic** — Independent of specific database engines.
//! - **Modular** — Composable and independently usable abstractions.
//! - **Type safe** — Leverage Rust's type system for compile-time guarantees.
//! - **Extensible** — Accommodate additional database implementations.
//! - **Lightweight** — Minimize external dependencies and runtime overhead.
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

pub mod datatype;
pub mod dialect;
pub mod parameter;
pub mod statement;
pub mod value;

pub use datatype::DataType;
pub use dialect::Dialect;
pub use dialect::ParseDialectError;
pub use parameter::Parameters;
pub use statement::CompiledStatement;
pub use statement::CompiledStatementError;
pub use value::Value;
pub use value::ValueConversionError;
