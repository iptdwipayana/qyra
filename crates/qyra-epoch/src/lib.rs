//! # Qyra Epoch
//!
//! Epoch — the database migration engine of Qyra.
//!
//! This crate provides a structured, reliable, and dialect-aware
//! approach to managing, versioning, and evolving relational
//! database schemas throughout an application's lifecycle.
//!
//! Epoch enables developers to define, execute, track, and revert
//! database schema changes in a consistent and reproducible manner
//! across different database engines and deployment environments.
//!
//! ## Responsibilities
//!
//! - Define migration abstractions and metadata.
//! - Provide database schema definitions and operations.
//! - Manage migration discovery, ordering, and validation.
//! - Compile schema operations into dialect-specific SQL statements.
//! - Coordinate migration execution and rollback.
//! - Maintain migration history and schema version tracking.
//! - Validate migration integrity through checksums.
//! - Coordinate transactional migration execution where supported.
//! - Prevent concurrent migration execution through locking.
//! - Provide migration and schema management error types.
//!
//! ## Architecture
//!
//! Epoch is organized around the following architectural components:
//!
//! - **Schema** — Structured representation of database tables,
//!   columns, indexes, constraints, and other database objects.
//! - **Operation** — Definitions of individual database schema
//!   modifications.
//! - **Migration** — Versioned collections of schema operations
//!   describing database changes.
//! - **Source** — Discovery and retrieval of migration definitions
//!   from supported sources.
//! - **Dialect** — Database-specific schema syntax, capabilities,
//!   and migration behavior.
//! - **Compiler** — Translation of schema operations into
//!   executable database-specific SQL statements.
//! - **Planner** — Determination of migration ordering, dependencies,
//!   and pending operations.
//! - **Executor** — Coordination of migration execution,
//!   rollback, and transactional behavior.
//! - **History** — Tracking of applied migrations, versions,
//!   checksums, and execution metadata.
//! - **Lock** — Coordination of exclusive migration execution
//!   to prevent conflicting schema modifications.
//!
//! ## Design Principles
//!
//! - **Versioned** — Maintain an explicit and traceable history
//!   of database schema changes.
//! - **Deterministic** — Ensure predictable migration ordering
//!   and reproducible schema evolution.
//! - **Database agnostic** — Represent schema operations
//!   independently of specific database implementations.
//! - **Dialect aware** — Respect database-specific schema
//!   capabilities, syntax, and limitations.
//! - **Reversible** — Support explicit rollback operations
//!   where schema changes can be safely reversed.
//! - **Transactional** — Preserve migration consistency through
//!   transactional execution where supported.
//! - **Integrity driven** — Detect unauthorized or accidental
//!   modifications to previously applied migrations.
//! - **Explicit** — Favor transparent and predictable schema
//!   modifications over implicit database changes.
//! - **Extensible** — Accommodate additional database dialects,
//!   schema operations, and migration sources.
//! - **Reliable** — Prioritize database consistency, migration
//!   safety, and recoverability.
//!
//! ## Supported Schema Operations
//!
//! Epoch is designed to accommodate operations involving:
//!
//! - Schemas.
//! - Tables.
//! - Columns.
//! - Primary keys.
//! - Foreign keys.
//! - Unique constraints.
//! - Check constraints.
//! - Indexes.
//! - Views.
//! - Sequences.
//! - Enumerated types.
//! - Database extensions.
//!
//! The availability of individual schema operations depends on
//! the capabilities of the target database dialect.
//!
//! ## Migration Lifecycle
//!
//! A migration progresses through the following stages:
//!
//! 1. Discovery of migration definitions.
//! 2. Validation of migration metadata and integrity.
//! 3. Resolution of migration ordering and dependencies.
//! 4. Acquisition of an exclusive migration lock.
//! 5. Reconciliation with the recorded migration history.
//! 6. Compilation into dialect-specific SQL statements.
//! 7. Execution of pending migration operations.
//! 8. Recording of migration execution metadata.
//! 9. Release of the migration lock.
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
//! Epoch integrates with the following Qyra components:
//!
//! - `qyra-core` — Foundational abstractions and shared types.
//! - `qyra-incant` — SQL construction and compilation engine.
//! - `qyra-pg` — PostgreSQL driver.
//! - `qyra-mysql` — MySQL driver.
//! - `qyra-sqlite` — SQLite driver.
//! - `qyra-cli` — Command-line interface for migration management.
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
