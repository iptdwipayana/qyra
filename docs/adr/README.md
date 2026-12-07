# Architectural Decision Records

Architectural Decision Records (ADRs) document significant architectural decisions made throughout the development of Qyra.

Each ADR describes the context of a decision, the selected approach, alternatives considered, and its consequences.

## Purpose

ADRs are maintained to:

- Preserve architectural reasoning.
- Establish consistent architectural boundaries.
- Document trade-offs and constraints.
- Prevent repeated architectural discussions.
- Provide historical context for future contributors.

## Naming Convention

ADR filenames follow the convention:

`NNNN-decision-title.md`

Examples:

- `0001-adopt-modular-workspace.md`
- `0002-establish-crate-dependency-boundaries.md`

The following rules apply:

- Use four-digit sequential numbering.
- Maintain a single numbering sequence across the project.
- Use lowercase kebab-case filenames.
- Never reuse previously assigned identifiers.
- Record one significant architectural decision per ADR.

## Status

| Status     | Description                                 |
| ---------- | ------------------------------------------- |
| Proposed   | Awaiting discussion or approval.            |
| Accepted   | Approved architectural decision.            |
| Rejected   | Considered but not approved.                |
| Deprecated | No longer applicable.                       |
| Superseded | Replaced by another architectural decision. |

## Lifecycle

1. Identify a significant architectural decision.
2. Create an ADR with the next available identifier.
3. Establish its context, decision, alternatives, and consequences.
4. Review the proposed decision.
5. Update its status according to the outcome.
6. Update the ADR index.

## Maintenance

Accepted ADRs are historical records.

Changes to accepted decisions must be recorded in new ADRs rather than silently modifying the original decisions.

When an ADR is superseded:

- Update the original ADR status to `Superseded`.
- Reference the replacement ADR.
- Reference the original decision in the replacement ADR.
- Update the ADR index.

Minor corrections that do not alter the meaning of a decision are permitted.

## Scope

An ADR should be created for significant decisions involving:

- Workspace architecture.
- Crate responsibilities and dependencies.
- Public API design principles.
- Shared abstractions and contracts.
- Database compatibility strategies.
- Execution and concurrency models.
- Error handling strategies.
- Dependency selection.
- Development and release conventions.

Minor implementation details do not require individual ADRs.

## Template

Use the [ADR template](template.md) when creating a new architectural decision record.

## Index

| ID       | Decision                                                                                                                       | Scope     | Status   | Date       |
| -------- | ------------------------------------------------------------------------------------------------------------------------------ | --------- | -------- | ---------- |
| ADR-0001 | [Adopt Modular Workspace](0001-adopt-modular-workspace.md)                                                                     | workspace | Accepted | 2026-12-06 |
| ADR-0002 | [Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)                                         | workspace | Accepted | 2026-12-07 |
| ADR-0003 | [Adopt Capability-Based Branching](0003-adopt-capability-based-branching.md)                                                   | workspace | Accepted | 2026-12-07 |
| ADR-0004 | [Adopt Conventional Commits](0004-adopt-conventional-commits.md)                                                               | workspace | Accepted | 2026-12-07 |
| ADR-0005 | [Automate Changelog Generation](0005-automate-changelog-generation.md)                                                         | workspace | Accepted | 2026-12-07 |
| ADR-0006 | [Establish Documentation Conventions](0006-establish-documentation-conventions.md)                                             | workspace | Accepted | 2026-12-07 |
| ADR-0007 | [Establish Core Architectural Boundaries](0007-establish-core-architectural-boundaries.md)                                     | core      | Accepted | 2026-12-07 |
| ADR-0008 | [Establish SQL Dialect Representation](0008-establish-sql-dialect-representation.md)                                           | core      | Accepted | 2026-12-07 |
| ADR-0009 | [Establish Database Type and Value Representation](0009-establish-database-type-and-value-representation.md)                   | core      | Accepted | 2026-12-07 |
| ADR-0010 | [Establish Compiled Statement and Parameter Representation](0010-establish-compiled-statement-and-parameter-representation.md) | core      | Accepted | 2026-12-07 |
| ADR-0011 | [Establish Error Handling Strategy](0011-establish-error-handling-strategy.md)                                                 | core      | Accepted | 2026-12-07 |

No architectural decision records have been registered yet.

## References

- [Documentation guidelines](../README.md)
- [Product Requirements Documents](../prd/README.md)
