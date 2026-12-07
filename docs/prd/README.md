# Product Requirements Documents

Product Requirements Documents (PRDs) define the objectives, requirements, constraints, and acceptance criteria of the Qyra SQL toolkit and its individual components.

PRDs establish what must be achieved before implementation begins.

## Purpose

PRDs are maintained to:

- Establish clear product objectives.
- Define functional and non-functional requirements.
- Maintain consistent development scope.
- Identify dependencies and constraints.
- Prevent unnecessary scope expansion.
- Establish measurable acceptance criteria.
- Track development progress.

## Organization

Qyra maintains:

- One primary product requirements document.
- One requirements document per major component.
- Additional capability-specific documents when necessary.

Component PRDs must align with the objectives established in the primary product PRD.

## Naming Convention

PRD filenames follow the convention:

`NNNN-product-or-capability.md`

Examples:

- `0001-qyra.md`
- `0002-core.md`
- `0003-incant.md`

The following rules apply:

- Use four-digit sequential numbering.
- Maintain a numbering sequence independent of ADR numbering.
- Use lowercase kebab-case filenames.
- Never reuse previously assigned identifiers.

## Status

| Status      | Description                              |
| ----------- | ---------------------------------------- |
| Draft       | Requirements are being established.      |
| In Review   | Awaiting review or approval.             |
| Approved    | Requirements have been agreed upon.      |
| In Progress | Implementation has started.              |
| Completed   | Acceptance criteria have been satisfied. |
| Deferred    | Development has been postponed.          |
| Cancelled   | Requirements are no longer pursued.      |

## Requirement Identification

Every requirement must have a stable identifier following the convention:

`SCOPE-TYPE-NNN`

### Requirement Types

| Type | Description                 |
| ---- | --------------------------- |
| FR   | Functional requirement.     |
| NFR  | Non-functional requirement. |
| AC   | Acceptance criterion.       |

### Example

| Identifier   | Description                           |
| ------------ | ------------------------------------- |
| CORE-FR-001  | A functional requirement of Core.     |
| CORE-NFR-001 | A non-functional requirement of Core. |
| CORE-AC-001  | An acceptance criterion of Core.      |

Identifiers must remain stable throughout the lifetime of a requirement.

Requirement identifiers may be referenced in ADRs, pull requests, implementation documentation, and tests whenever appropriate.

## Requirement Priorities

Qyra follows the MoSCoW prioritization method.

| Priority | Description                                 |
| -------- | ------------------------------------------- |
| Must     | Required for completion.                    |
| Should   | Important but not mandatory.                |
| Could    | Desirable enhancement.                      |
| Won't    | Explicitly excluded from the current scope. |

## Lifecycle

1. Identify the product or capability requirements.
2. Create or update the relevant PRD.
3. Establish objectives, requirements, and constraints.
4. Define measurable acceptance criteria.
5. Review and approve the requirements.
6. Record relevant architectural decisions.
7. Implement the approved requirements.
8. Verify acceptance criteria.
9. Update the PRD status and index.

## Maintenance

PRDs are living documents.

They must be updated whenever:

- Requirements change.
- Scope is expanded or reduced.
- Constraints or dependencies change.
- Architectural decisions affect requirements.
- Acceptance criteria are satisfied.
- Development status changes.

Update the `Last Updated` field whenever meaningful changes are made.

New or modified requirements must be reviewed before implementation.

## Template

Use the [PRD template](template.md) when creating a new product requirements document.

## Index

| ID       | Product or Capability | Scope     | Status      | Target Release |
| -------- | --------------------- | --------- | ----------- | -------------- |
| PRD-0001 | [Qyra](0001-qyra.md)  | workspace | Approved    | v0.1.0 (MVP)   |
| PRD-0002 | [Core](0002-core.md)  | core      | In Progress | v0.1.0 (MVP)   |

No product requirements documents have been registered yet.

## References

- [Documentation guidelines](../README.md)
- [Architectural Decision Records](../adr/README.md)
