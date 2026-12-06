//! # Qyra Bind
//!
//! Bind — the object-relational mapping engine of Qyra.
//!
//! This crate provides a structured, type-safe, and extensible
//! approach to mapping relational database records into Rust
//! entities and managing their persistence throughout an
//! application's lifecycle.
//!
//! Bind bridges the gap between application-level data models
//! and relational databases by leveraging Incant for SQL query
//! construction and Qyra's database drivers for query execution.
//!
//! ## Responsibilities
//!
//! - Define entity abstractions and metadata.
//! - Provide entity-to-record and record-to-entity mapping.
//! - Manage entity persistence and retrieval.
//! - Provide relationship definitions and traversal.
//! - Support eager and lazy relationship loading.
//! - Provide entity lifecycle hooks and change tracking.
//! - Support transactional persistence operations.
//! - Provide entity mapping and persistence error types.
//!
//! ## Architecture
//!
//! Bind is organized around the following architectural components:
//!
//! - **Entity** — Representation of persistent application data.
//! - **Metadata** — Structural information about entities,
//!   attributes, constraints, and database mappings.
//! - **Mapping** — Transformation between Rust entities and
//!   relational database records.
//! - **Relationship** — Definitions and management of associations
//!   between entities.
//! - **Persistence** — Coordination of entity creation, retrieval,
//!   modification, and deletion.
//! - **Repository** — Abstractions for querying and persisting
//!   entities.
//! - **Lifecycle** — Management of entity states, lifecycle hooks,
//!   and change tracking.
//!
//! ## Design Principles
//!
//! - **Type safe** — Leverage Rust's type system to enforce
//!   entity and mapping correctness where possible.
//! - **Database agnostic** — Abstract database-specific behavior
//!   through shared contracts and database drivers.
//! - **Composable** — Integrate seamlessly with Incant's query
//!   construction capabilities.
//! - **Explicit** — Favor predictable persistence behavior and
//!   transparent database interactions.
//! - **Modular** — Separate entity definitions, mapping,
//!   relationships, and persistence concerns.
//! - **Extensible** — Accommodate custom mappings, entity behaviors,
//!   and persistence strategies.
//! - **Efficient** — Minimize unnecessary allocations, database
//!   round trips, and runtime overhead.
//!
//! ## Relationship Types
//!
//! Bind is designed to accommodate the following relationship types:
//!
//! - One-to-one.
//! - One-to-many.
//! - Many-to-one.
//! - Many-to-many.
//!
//! ## Ecosystem
//!
//! Bind integrates with the following Qyra components:
//!
//! - `qyra-core` — Foundational abstractions and shared types.
//! - `qyra-incant` — SQL query construction and compilation engine.
//! - `qyra-pg` — PostgreSQL driver.
//! - `qyra-mysql` — MySQL driver.
//! - `qyra-sqlite` — SQLite driver.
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
