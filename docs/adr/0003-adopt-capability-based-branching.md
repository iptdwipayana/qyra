# ADR-0003: Adopt Capability-Based Branching

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** workspace
- **Related PRDs:** None
- **Related ADRs:** [ADR-0001](0001-adopt-modular-workspace.md), [ADR-0002](0002-establish-crate-dependency-boundaries.md)

## Context

Qyra is developed as a modular Cargo workspace containing multiple crates with distinct responsibilities and development lifecycles.

A consistent branching strategy is required to isolate development work, maintain stable releases, preserve meaningful commit history, and coordinate changes across workspace components.

Branches organized around entire crates may become excessively large and difficult to review. Conversely, branches organized around individual files or methods may introduce unnecessary development overhead.

The branching strategy must balance development isolation, reviewability, traceability, and maintainability.

## Decision

Qyra adopts a lightweight Git Flow strategy with capability-based temporary branches and merge commits.

### Permanent Branches

| Branch    | Responsibility                                        |
| --------- | ----------------------------------------------------- |
| `main`    | Maintains stable, release-ready code.                 |
| `develop` | Integrates completed development work before release. |

Both branches are permanent and must not be deleted.

Normal development work must originate from `develop` and must not be committed directly to `main`.

### Temporary Branches

| Type       | Purpose                                                                       |
| ---------- | ----------------------------------------------------------------------------- |
| `feature`  | Introduce new functionality.                                                  |
| `fix`      | Resolve defects during development.                                           |
| `refactor` | Improve implementation or architecture without introducing new functionality. |
| `perf`     | Improve performance.                                                          |
| `test`     | Introduce or improve tests.                                                   |
| `docs`     | Introduce or update documentation.                                            |
| `style`    | Apply formatting or stylistic changes.                                        |
| `build`    | Modify build configuration or dependency management.                          |
| `ci`       | Introduce or update continuous integration workflows.                         |
| `chore`    | Perform repository maintenance.                                               |
| `release`  | Prepare a new release.                                                        |
| `hotfix`   | Resolve urgent defects in released versions.                                  |

Temporary branches must be deleted after their work has been successfully integrated, unless continued maintenance is required.

### Naming Convention

Temporary branches follow the convention:

`<type>/<scope>/<description>`

| Component     | Description                                       |
| ------------- | ------------------------------------------------- |
| `type`        | Classification of the development work.           |
| `scope`       | Affected crate, component, or repository concern. |
| `description` | Concise description of the intended change.       |

Branch names must use lowercase kebab-case within each segment.

Crate-specific scopes omit the `qyra-` prefix.

### Branch Scopes

| Scope          | Component                               |
| -------------- | --------------------------------------- |
| `workspace`    | Workspace-wide changes.                 |
| `qyra`         | Qyra facade.                            |
| `core`         | Foundational abstractions.              |
| `incant`       | SQL query construction.                 |
| `bind`         | Object-relational mapping.              |
| `epoch`        | Schema management and migrations.       |
| `pg`           | PostgreSQL driver.                      |
| `sqlite`       | SQLite driver.                          |
| `mysql`        | MySQL driver.                           |
| `cli`          | Command-line interface.                 |
| `adr`          | Architectural Decision Records.         |
| `prd`          | Product Requirements Documents.         |
| `architecture` | Cross-component architectural concerns. |
| `deps`         | Dependency management.                  |

Additional scopes may be introduced when justified by development requirements.

### Branch Name Examples

```text
feature/core/dialect
feature/core/value
feature/incant/comparison-operator
feature/bind/entity
feature/epoch/migration

fix/core/value-conversion
refactor/incant/expression-ast
perf/pg/row-decoding
test/core/statement

docs/adr/dependency-boundaries
docs/prd/core-foundation
docs/workspace/documentation-conventions

build/workspace/configure-features
ci/workspace/feature-testing
chore/deps/update-dependencies
```

Release and hotfix branches are exceptions to the three-level naming convention:

```text
release/v0.1.0
hotfix/v0.1.1
```

### Capability-Based Granularity

Each temporary development branch should represent one cohesive capability or logical change.

A capability may involve multiple files, modules, tests, documentation updates, and commits.

Branches should not be organized exclusively around:

- Entire crates containing unrelated capabilities.
- Individual source files.
- Individual methods or functions.
- Minor implementation details that belong to an existing capability.

Related changes should remain within the same branch when they contribute to a single coherent objective.

Branch names must avoid Git reference namespace conflicts. For example, `feature/core` and `feature/core/value` cannot coexist.

### Branch Lifecycle

| Branch Type   | Origin    | Integration Target   |
| ------------- | --------- | -------------------- |
| Feature       | `develop` | `develop`            |
| Fix           | `develop` | `develop`            |
| Refactor      | `develop` | `develop`            |
| Performance   | `develop` | `develop`            |
| Test          | `develop` | `develop`            |
| Documentation | `develop` | `develop`            |
| Style         | `develop` | `develop`            |
| Build         | `develop` | `develop`            |
| CI            | `develop` | `develop`            |
| Chore         | `develop` | `develop`            |
| Release       | `develop` | `main` and `develop` |
| Hotfix        | `main`    | `main` and `develop` |

Development branches must satisfy applicable verification requirements before integration.

These requirements include:

- Source code formatting.
- Workspace compilation.
- Clippy lint compliance.
- Applicable unit and integration tests.
- Documentation generation.
- Relevant PRD acceptance criteria.

Verification requirements may be applied according to the nature and scope of the changes.

### Merge Strategy

Qyra uses merge commits when integrating temporary branches into permanent branches.

Squash merging is not the default integration strategy.

Preserving individual commits maintains development traceability and allows automated changelog generation to retain meaningful Conventional Commit entries.

For local merges, the `--no-ff` option should be used to explicitly preserve the branch integration event.

### Branching Workflow

```mermaid
gitGraph
    commit id: "Initialize workspace"
    branch develop
    checkout develop
    branch feature/core/dialect
    checkout feature/core/dialect
    commit id: "Implement dialect"
    commit id: "Add dialect tests"
```
