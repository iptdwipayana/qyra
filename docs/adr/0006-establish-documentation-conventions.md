# ADR-0006: Establish Documentation Conventions

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** workspace
- **Related PRDs:** None
- **Related ADRs:** [ADR-0001](0001-adopt-modular-workspace.md), [ADR-0002](0002-establish-crate-dependency-boundaries.md), [ADR-0003](0003-adopt-capability-based-branching.md), [ADR-0004](0004-adopt-conventional-commits.md), [ADR-0005](0005-automate-changelog-generation.md)

## Context

Qyra is developed as a modular SQL toolkit containing multiple components with distinct responsibilities, requirements, and architectural boundaries.

As the ecosystem grows, undocumented requirements and architectural decisions may introduce inconsistent implementations, unnecessary abstractions, scope expansion, and recurring architectural discussions.

Postponing documentation until implementation is completed may also result in incomplete documentation, undocumented public API contracts, and inconsistencies between intended and actual behavior.

A consistent documentation strategy is required to preserve architectural reasoning, establish product requirements, maintain implementation traceability, and support long-term maintainability.

## Decision

Qyra adopts a documentation-driven development approach in which product requirements, architectural decisions, source code documentation, and automated changelogs serve distinct but complementary purposes.

Documentation must evolve alongside development rather than being treated as a separate activity performed after implementation.

### Documentation Responsibilities

| Documentation                  | Responsibility                                                      | Source            |
| ------------------------------ | ------------------------------------------------------------------- | ----------------- |
| Project documentation          | Product introduction, ecosystem overview, and development guidance. | `README.md`       |
| Documentation guidelines       | Documentation and development conventions.                          | `docs/README.md`  |
| Architectural Decision Records | Significant architectural decisions and their reasoning.            | `docs/adr/`       |
| Product Requirements Documents | Objectives, requirements, constraints, and acceptance criteria.     | `docs/prd/`       |
| Source code documentation      | API contracts, behavior, constraints, and usage examples.           | Rust source files |
| Changelog                      | Historical record of completed changes.                             | `CHANGELOG.md`    |

Each documentation source must maintain its designated responsibility and avoid unnecessary duplication.

### Documentation Structure

```text
docs/
├── README.md
├── adr/
│   ├── README.md
│   ├── template.md
│   └── NNNN-decision-title.md
└── prd/
    ├── README.md
    ├── template.md
    └── NNNN-product-or-capability.md
```

Additional documentation directories may be introduced when justified by development requirements.

### Architectural Decision Records

Architectural Decision Records (ADRs) document significant architectural decisions, including their context, alternatives, reasoning, and consequences.

ADRs must be maintained according to the following conventions:

- Use four-digit, globally sequential identifiers.
- Use lowercase kebab-case filenames.
- Maintain a single ADR numbering sequence across the workspace.
- Record one significant architectural decision per ADR.
- Use the established ADR template.
- Register every ADR in the central ADR index.
- Never reuse previously assigned identifiers.
- Preserve accepted decisions as historical records.

ADR filenames follow the convention:

`NNNN-decision-title.md`

ADR titles follow the convention:

`ADR-NNNN: Decision Title`

### ADR Lifecycle

| Status     | Description                                 |
| ---------- | ------------------------------------------- |
| Proposed   | Awaiting discussion or approval.            |
| Accepted   | Approved architectural decision.            |
| Rejected   | Considered but not approved.                |
| Deprecated | No longer applicable.                       |
| Superseded | Replaced by another architectural decision. |

Changes to accepted architectural decisions must be recorded through superseding ADRs.

The original ADR must be updated to reference its replacement, and the replacement ADR must reference the original decision.

Minor corrections that do not alter the meaning of an accepted decision are permitted.

### ADR Scope

ADRs should be created for significant decisions involving:

- Workspace architecture.
- Crate responsibilities and dependency boundaries.
- Shared abstractions and contracts.
- Public API design principles.
- Database compatibility and dialect strategies.
- Error handling strategies.
- Execution and concurrency models.
- External dependency selection.
- Development and release conventions.

Individual structs, methods, functions, and minor implementation details do not automatically require separate ADRs.

### Product Requirements Documents

Product Requirements Documents (PRDs) define what Qyra intends to achieve and establish the requirements necessary to satisfy its objectives.

Qyra maintains:

- One primary product PRD.
- One PRD per major component.
- Additional capability-specific PRDs when justified by complexity or scope.

Component PRDs must align with the objectives and constraints established in the primary product PRD.

PRDs must be maintained according to the following conventions:

- Use four-digit sequential identifiers.
- Maintain a numbering sequence independent of ADR numbering.
- Use lowercase kebab-case filenames.
- Use the established PRD template.
- Register every PRD in the central PRD index.
- Maintain stable requirement identifiers.
- Update requirements and acceptance criteria as development evolves.
- Record meaningful document updates through the `Last Updated` field.

PRD filenames follow the convention:

`NNNN-product-or-capability.md`

PRD titles follow the convention:

`PRD-NNNN: Product or Capability Title`

### PRD Lifecycle

| Status      | Description                              |
| ----------- | ---------------------------------------- |
| Draft       | Requirements are being established.      |
| In Review   | Awaiting review or approval.             |
| Approved    | Requirements have been agreed upon.      |
| In Progress | Implementation has started.              |
| Completed   | Acceptance criteria have been satisfied. |
| Deferred    | Development has been postponed.          |
| Cancelled   | Requirements are no longer pursued.      |

Unlike ADRs, PRDs are living documents.

Requirements, constraints, dependencies, milestones, and acceptance criteria may be updated when necessary.

New or modified requirements must be reviewed before implementation.

### Requirement Identification

Requirements and acceptance criteria follow the identification convention:

`SCOPE-TYPE-NNN`

| Type | Description                 |
| ---- | --------------------------- |
| FR   | Functional requirement.     |
| NFR  | Non-functional requirement. |
| AC   | Acceptance criterion.       |

Examples:

```text
CORE-FR-001
CORE-NFR-001
CORE-AC-001
INCANT-FR-001
EPOCH-NFR-001
```

Requirement identifiers must remain stable throughout the lifetime of their corresponding requirements.

Identifiers may be referenced in:

- Related PRDs.
- Architectural Decision Records.
- Source code documentation.
- Tests.
- Conventional Commit footers.
- Pull requests.

Acceptance criteria should be measurable and traceable to the requirements they verify.

### Requirement Prioritization

Qyra adopts the MoSCoW prioritization method.

| Priority | Description                                 |
| -------- | ------------------------------------------- |
| Must     | Required for completion.                    |
| Should   | Important but not mandatory.                |
| Could    | Desirable enhancement.                      |
| Won't    | Explicitly excluded from the current scope. |

Requirements must be prioritized according to their importance within the defined development scope.

Deferred functionality must not be introduced implicitly during implementation.

### Source Code Documentation

All Rust source files must begin with concise module-level documentation using `//!`.

Public types, traits, functions, methods, and other applicable public items should include documentation using `///`.

Documentation must be introduced alongside implementation rather than postponed until a later development phase.

Source code documentation should describe:

- Purpose and responsibilities.
- Public API behavior.
- Usage contracts.
- Relevant constraints.
- Error conditions.
- Panic conditions.
- Safety requirements.

The following Rustdoc sections must be included whenever applicable:

| Section      | Responsibility                                        |
| ------------ | ----------------------------------------------------- |
| `# Examples` | Demonstrate practical usage.                          |
| `# Errors`   | Describe returned error conditions.                   |
| `# Panics`   | Describe conditions under which execution may panic.  |
| `# Safety`   | Describe requirements for safely using an unsafe API. |

Usage examples should be executable documentation tests whenever practical.

Documentation must remain concise and avoid unnecessarily repeating information already expressed clearly by the implementation.

All source code documentation must comply with workspace Rustdoc and Clippy lint configurations.

### Implementation Standards

Implementation must follow approved product requirements, architectural decisions, and established naming conventions.

The following standards apply:

- Prefer clean, readable, and maintainable code.
- Establish relevant naming conventions before implementation.
- Preserve approved architectural boundaries.
- Include unit tests whenever practical.
- Include usage examples whenever applicable.
- Avoid unnecessary dependencies.
- Avoid premature abstractions.
- Follow workspace Rust, Rustdoc, and Clippy configurations.
- Maintain consistency between documentation and actual implementation.

Documentation and tests should be treated as part of implementation rather than optional follow-up activities.

### Documentation-Driven Development Workflow

Development follows the sequence below:

```mermaid
flowchart TD
    A[Define product requirements] --> B[Review and approve requirements]
    B --> C[Identify architectural decisions]
    C --> D[Record and approve applicable ADRs]
    D --> E[Establish module boundaries and naming]
    E --> F[Implement functionality]
    F --> G[Verify documentation and tests]
    G --> H[Evaluate acceptance criteria]
    H --> I[Integrate completed changes]
    I --> J[Regenerate changelog]
```

Not every development capability requires a new ADR or PRD.

Existing approved documents should be referenced whenever they adequately describe the requirements and architectural decisions applicable to the capability.

### Documentation Verification

Applicable development changes must satisfy the following verification requirements:

- Documentation accurately reflects actual implementation.
- Public API documentation is present where required.
- Documentation examples compile and execute where applicable.
- Rustdoc generation completes without warnings.
- Unit and integration tests satisfy relevant requirements.
- Internal documentation references remain valid.
- Related ADR and PRD indexes remain consistent.
- Acceptance criteria reflect verified development progress.

Documentation must not represent planned or proposed functionality as completed.

### Version Control

Documentation is maintained within the same Git repository as the implementation.

Documentation-specific branches follow the capability-based branching convention established in ADR-0003.

Documentation commits follow the Conventional Commit convention established in ADR-0004.

Examples:

```text
docs(adr): record architectural decision
docs(prd): establish component requirements
docs(core): document public value representation
```

Documentation changes directly related to a capability may be included within the corresponding feature branch.

### Changelog Integration

Completed documentation changes may be recorded in the automatically generated changelog.

The changelog remains governed by the generation strategy established in ADR-0005.

ADRs preserve architectural reasoning, PRDs preserve product requirements, and the changelog preserves completed change history.

These documentation types must not replace one another.

## Alternatives Considered

### Implementation-First Documentation

Prioritize implementation and introduce documentation after functionality is completed.

This approach reduces initial documentation effort but increases the risk of undocumented decisions, inconsistent requirements, and incomplete API contracts.

### Source Code Documentation Only

Maintain documentation exclusively within Rust source files and generated Rustdoc.

This approach keeps implementation documentation close to the code but does not adequately preserve product requirements, architectural reasoning, or development decisions.

### Comprehensive Upfront Documentation

Define all product requirements, architectural decisions, and implementation details before development begins.

This approach provides extensive initial planning but risks premature decisions, unnecessary documentation overhead, and reduced adaptability as requirements evolve.

### Incremental Documentation-Driven Development

Maintain product requirements, architectural decisions, source code documentation, and changelogs as complementary resources throughout development.

This approach establishes sufficient direction before implementation while allowing documentation and requirements to evolve incrementally.

This alternative was selected.

## Consequences

### Positive

- Clear separation between requirements, architectural decisions, and implementation documentation.
- Improved architectural consistency.
- Traceability between requirements and completed functionality.
- Preservation of significant architectural reasoning.
- Improved public API documentation quality.
- Reduced risk of undocumented behavior.
- Earlier identification of scope expansion and architectural inconsistencies.
- Improved maintainability and contributor onboarding.
- Consistent documentation across workspace components.
- Compatibility with existing branching, commit, and changelog conventions.

### Negative

- Requires additional documentation effort during development.
- Requires consistent maintenance of ADR and PRD indexes.
- Requirements and implementation must remain synchronized.
- Architectural changes may require additional decision records.
- Documentation updates may increase the scope of individual development changes.
- Excessive documentation may introduce unnecessary overhead if conventions are applied without consideration of scope.

## References

- [ADR-0001: Adopt Modular Workspace](0001-adopt-modular-workspace.md)
- [ADR-0002: Establish Crate Dependency Boundaries](0002-establish-crate-dependency-boundaries.md)
- [ADR-0003: Adopt Capability-Based Branching](0003-adopt-capability-based-branching.md)
- [ADR-0004: Adopt Conventional Commits](0004-adopt-conventional-commits.md)
- [ADR-0005: Automate Changelog Generation](0005-automate-changelog-generation.md)
- [Documentation Guidelines](../README.md)
- [ADR Guidelines](README.md)
- [ADR Template](template.md)
- [PRD Guidelines](../prd/README.md)
- [PRD Template](../prd/template.md)
- [The Rustdoc Book](https://doc.rust-lang.org/rustdoc/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
