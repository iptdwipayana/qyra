# ADR-0004: Adopt Conventional Commits

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** workspace
- **Related PRDs:** None
- **Related ADRs:** [ADR-0001](0001-adopt-modular-workspace.md), [ADR-0003](0003-adopt-capability-based-branching.md)

## Context

Qyra is developed as a modular Cargo workspace with multiple independently maintained components.

As development progresses, Git history must provide a consistent and meaningful record of changes across the ecosystem.

Unstructured commit messages make it difficult to identify the nature, scope, and significance of individual changes. They also complicate automated changelog generation and release version determination.

A standardized commit message convention is required to improve development traceability, maintainability, and release automation.

## Decision

Qyra adopts the [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) specification for commit messages.

All manually authored development commits must follow the established convention.

### Commit Message Format

```text
<type>(<scope>)<optional-!>: <description>

[optional body]

[optional footer(s)]
```

| Component              | Requirement | Description                                     |
| ---------------------- | ----------- | ----------------------------------------------- |
| Type                   | Required    | Classification of the change.                   |
| Scope                  | Required    | Affected component or repository concern.       |
| Breaking change marker | Conditional | Indicates a breaking change using `!`.          |
| Description            | Required    | Concise summary of the change.                  |
| Body                   | Optional    | Additional context and reasoning.               |
| Footer                 | Optional    | Breaking change details and related references. |

The scope is mandatory under Qyra's conventions, although the Conventional Commits specification defines it as optional.

### Commit Types

| Type        | Description                                                               |
| ----------- | ------------------------------------------------------------------------- |
| `feat`      | Introduce new functionality.                                              |
| `fix`       | Resolve incorrect behavior or defects.                                    |
| `docs`      | Introduce or update documentation.                                        |
| `refactor`  | Restructure code without introducing functionality or correcting defects. |
| `perf`      | Improve performance.                                                      |
| `test`      | Introduce or improve tests.                                               |
| `build`     | Modify build configuration or dependency management.                      |
| `ci`        | Introduce or update continuous integration workflows.                     |
| `chore`     | Perform repository maintenance.                                           |
| `style`     | Modify formatting without changing behavior.                              |
| `revert`    | Revert a previous change.                                                 |
| `change`    | Modify existing functionality.                                            |
| `deprecate` | Mark functionality as deprecated.                                         |
| `remove`    | Remove existing functionality.                                            |
| `security`  | Address security-related concerns.                                        |

The commit type must describe the primary purpose of the change.

### Commit Scopes

| Scope          | Component                                            |
| -------------- | ---------------------------------------------------- |
| `workspace`    | Workspace configuration and repository-wide changes. |
| `qyra`         | Qyra facade.                                         |
| `core`         | Foundational abstractions and shared types.          |
| `incant`       | SQL query construction and compilation.              |
| `bind`         | Object-relational mapping.                           |
| `epoch`        | Schema management and migrations.                    |
| `pg`           | PostgreSQL driver.                                   |
| `sqlite`       | SQLite driver.                                       |
| `mysql`        | MySQL driver.                                        |
| `cli`          | Command-line interface.                              |
| `adr`          | Architectural Decision Records.                      |
| `prd`          | Product Requirements Documents.                      |
| `architecture` | Cross-component architectural concerns.              |
| `deps`         | Dependency management.                               |
| `changelog`    | Generated changelog maintenance.                     |
| `release`      | Release preparation and management.                  |

Crate-specific scopes omit the `qyra-` prefix.

Additional scopes may be introduced when justified by development requirements.

### Description Guidelines

Commit descriptions must:

- Be concise and descriptive.
- Use the imperative mood.
- Begin with a lowercase letter unless a proper noun requires capitalization.
- Avoid trailing punctuation.
- Describe the purpose of the change.
- Avoid vague or ambiguous wording.

Preferred descriptions:

```text
feat(core): introduce database value representation
fix(incant): correct parameter indexing
docs(adr): record crate dependency boundaries
test(core): verify statement parameter ordering
```

Discouraged descriptions:

```text
update code
fix stuff
feat(core): changes
feat(core): added some functions
```

### Commit Body

A commit body should be included when the description alone cannot adequately explain the change.

The body may describe:

- The motivation behind the change.
- Relevant architectural considerations.
- Implementation constraints.
- Behavioral differences.
- Related requirements or decisions.

The body must be separated from the commit description by a blank line.

Example:

```text
refactor(core): simplify shared value representation

Separate database value representation from backend-specific
encoding to preserve the independence of the foundational crate.
```

### Commit Footers

Commit footers may reference related issues, requirements, architectural decisions, or breaking changes.

Example:

```text
feat(core): introduce shared database value representation

Provide a common representation of values consumed by query
construction and database execution components.

Refs: CORE-FR-001
Refs: ADR-0002
```

Requirement and ADR references must correspond to existing records.

### Breaking Changes

Breaking changes must be explicitly identified using the `!` marker, a `BREAKING CHANGE:` footer, or both.

Example:

```text
feat(core)!: redesign database value representation

BREAKING CHANGE: the previous value representation has been
replaced with an incompatible public interface.
```

Breaking changes may occur under any commit type.

Significant breaking changes should include sufficient information to communicate their impact on consumers.

### Commit Granularity

Each commit should represent one cohesive and meaningful change.

Commits should:

- Maintain a clear and identifiable purpose.
- Include related implementation, documentation, and tests when appropriate.
- Avoid combining unrelated changes.
- Preserve a valid and verifiable workspace whenever practical.
- Remain sufficiently focused to support review and debugging.

A capability-based branch may contain multiple Conventional Commits.

Individual source files do not necessarily require separate commits when they belong to the same cohesive change.

### Merge Commits

Qyra preserves individual development commits through merge-based integration, as established in ADR-0003.

Automatically generated merge commits are exempt from the mandatory Conventional Commit format.

Manually authored development commits within merged branches must remain compliant with the convention.

Merge commits must not replace or obscure the meaningful development history of a capability.

### Changelog Integration

Conventional Commit types and scopes provide structured input for automated changelog generation.

The following classifications are supported by the established changelog configuration:

| Commit Type          | Changelog Category     |
| -------------------- | ---------------------- |
| `feat`               | Added                  |
| `refactor`, `change` | Changed                |
| `deprecate`          | Deprecated             |
| `remove`             | Removed                |
| `fix`                | Fixed                  |
| `security`           | Security               |
| `perf`               | Performance            |
| `docs`               | Documentation          |
| `test`               | Testing                |
| `build`              | Build                  |
| `ci`                 | Continuous Integration |
| `style`              | Styling                |
| `chore`              | Maintenance            |
| `revert`             | Reverted               |

Generated changelog updates and release maintenance commits may be excluded from changelog generation to prevent redundant entries.

The detailed changelog generation strategy is maintained separately.

### Semantic Versioning

Conventional Commits provide information that may be used to determine release version changes.

| Change                            | General Versioning Impact              |
| --------------------------------- | -------------------------------------- |
| Bug fix                           | Patch version.                         |
| Backward-compatible functionality | Minor version.                         |
| Breaking change                   | Major version after API stabilization. |
| Documentation and maintenance     | No inherent version increment.         |

During initial `0.x` development, breaking changes do not necessarily require advancement to version `1.0.0`.

Release version determination must follow Qyra's established versioning policy and release configuration.

Commit classification does not automatically publish a release.

## Alternatives Considered

### Unstructured Commit Messages

Allow contributors to write commit messages without a standardized format.

This approach provides maximum flexibility but reduces consistency, traceability, and compatibility with automated release tooling.

### Custom Commit Convention

Define a project-specific commit message format independently of existing specifications.

This approach allows complete customization but requires additional documentation, tooling, and contributor familiarization.

### Conventional Commits

Adopt an established specification with Qyra-specific types, scopes, and description guidelines.

This approach provides standardized commit messages, compatibility with existing tooling, and sufficient flexibility for the modular workspace.

This alternative was selected.

## Consequences

### Positive

- Consistent and readable Git history.
- Clear classification of development changes.
- Component-level change traceability.
- Compatibility with automated changelog generation.
- Improved semantic versioning support.
- Simplified identification of breaking changes.
- Improved code review and debugging workflows.
- Compatibility with capability-based branching.

### Negative

- Requires consistent adherence to commit message conventions.
- Contributors must understand commit types and scopes.
- Some changes may require judgment when selecting an appropriate commit type.
- Existing tooling and automation must remain consistent with supported commit classifications.
- Enforcement may require additional development tooling as the project grows.

## References

- [ADR-0001: Adopt Modular Workspace](0001-adopt-modular-workspace.md)
- [ADR-0003: Adopt Capability-Based Branching](0003-adopt-capability-based-branching.md)
- [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
- [Documentation Guidelines](../README.md)
