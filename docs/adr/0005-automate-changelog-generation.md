# ADR-0005: Automate Changelog Generation

- **Status:** Accepted
- **Date:** 2026-12-07
- **Scope:** workspace
- **Related PRDs:** None
- **Related ADRs:** [ADR-0001](0001-adopt-modular-workspace.md), [ADR-0003](0003-adopt-capability-based-branching.md), [ADR-0004](0004-adopt-conventional-commits.md)

## Context

Qyra maintains multiple components within a modular Cargo workspace and follows synchronized versioning across its crates.

As development progresses, maintaining a changelog manually introduces additional maintenance overhead, risks inconsistent change descriptions, and may result in undocumented changes.

Qyra has adopted Conventional Commits to provide structured commit messages containing meaningful classifications and component scopes.

This structured commit history provides a reliable foundation for automated changelog generation.

An automated approach is required to maintain a consistent, traceable, and reproducible record of changes throughout the development and release lifecycle.

## Decision

Qyra adopts [git-cliff](https://git-cliff.org/) as its changelog generation tool.

Git commit history serves as the source of truth for changelog entries.

The generated changelog follows the principles of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), extended with development-related categories, and aligns with [Semantic Versioning](https://semver.org/).

### Changelog Organization

Qyra maintains a single workspace-level changelog:

`CHANGELOG.md`

Individual workspace crates do not maintain separate changelogs.

Component-specific changes are identified through Conventional Commit scopes.

This approach aligns with the synchronized versioning strategy established in ADR-0001.

### Configuration

The git-cliff configuration resides at the workspace root:

`cliff.toml`

The configuration defines:

- Changelog header, body, and footer templates.
- Commit parsing and filtering rules.
- Commit classification and grouping.
- Component scope formatting.
- Breaking change identification.
- Commit ordering.
- Release tag patterns.
- Version bump calculation rules.

The configuration must be committed to version control to ensure consistent changelog generation across development environments.

The changelog must not be edited manually. Changes to its generated structure or formatting must be made through `cliff.toml`.

### Commit Classification

Changelog entries are classified according to the Conventional Commit types established in ADR-0004.

| Commit Type              | Changelog Category     |
| ------------------------ | ---------------------- |
| `feat`                   | Added                  |
| `refactor`, `change`     | Changed                |
| `deprecate`              | Deprecated             |
| `remove`                 | Removed                |
| `fix`                    | Fixed                  |
| `security`               | Security               |
| `perf`                   | Performance            |
| `docs`                   | Documentation          |
| `test`                   | Testing                |
| `build`                  | Build                  |
| `ci`                     | Continuous Integration |
| `style`                  | Styling                |
| `chore`                  | Maintenance            |
| `revert`                 | Reverted               |
| Other conventional types | Other                  |

Development-related changes are retained to provide a comprehensive record of Qyra's evolution.

Categories without corresponding changes are omitted from the generated changelog.

### Commit Entry Formatting

Generated changelog entries include:

- The component scope, when available.
- The commit description.
- An abbreviated Git commit identifier.
- A breaking change indicator, when applicable.

Example:

```markdown
### Added

- **core:** Introduce database value representation (`a1b2c3d`)

### Fixed

- **incant:** Correct parameter indexing (`e4f5a6b`)
```

Breaking changes must remain identifiable regardless of their commit classification.

### Commit Filtering

Automatically generated non-conventional merge commits are excluded from changelog entries.

Meaningful Conventional Commits from merged branches remain eligible for inclusion.

Generated changelog maintenance commits and release maintenance commits are excluded to prevent redundant entries.

The following commit scopes and types are excluded:

- `chore(changelog)`
- `docs(changelog)`
- `chore(release)`

Breaking changes must be protected from unintended exclusion.

Filtering rules must remain consistent with the commit conventions established in ADR-0004.

### Unreleased Changes

Changes that have not been included in a tagged release are recorded under:

```markdown
## [Unreleased]
```

During initial development, all qualifying commits remain under this section until the first release is established.

The workspace package version does not independently constitute a published release.

### Release Tags

Release tags follow the convention:

`vMAJOR.MINOR.PATCH`

Examples:

- `v0.1.0`
- `v0.2.0`
- `v1.0.0`

Stable release tags are created on the `main` branch according to the branching strategy established in ADR-0003.

Git-cliff uses matching release tags to determine changelog release boundaries.

Release headings omit the `v` prefix and include the corresponding release date.

Example:

```markdown
## [0.1.0] - YYYY-MM-DD

### Added

- Initial release.
```

Support for pre-release tag formats may be introduced when required.

### Version Calculation

Git-cliff may be used to calculate proposed release versions from Conventional Commits.

The initial release version is `0.1.0`.

During initial `0.x` development, breaking changes do not automatically require advancement to version `1.0.0`.

Calculated versions are treated as release preparation inputs rather than automatic authorization to publish a release.

Workspace package versions, Git tags, and release publication must remain explicitly coordinated.

### Generation Workflow

The changelog is generated from committed Git history.

A valid Git commit must exist before changelog generation can be performed.

Preview the generated changelog:

```sh
git cliff
```

Regenerate the workspace changelog:

```sh
git cliff --output CHANGELOG.md
```

Preview unreleased changes:

```sh
git cliff --unreleased
```

Calculate a proposed release version:

```sh
git cliff --bumped-version
```

The generated changelog must be reviewed before committing.

Changelog generation may occur after capability integration, before release preparation, or whenever an updated changelog is required.

Generated changelog changes are committed using the following convention:

```text
chore(changelog): regenerate changelog
```

### Automation

Changelog generation may be integrated with:

- Local Git aliases.
- Repository-managed Git hooks.
- Continuous integration workflows.
- Release preparation workflows.

Local Git aliases provide convenient access to common changelog operations but are not required for repository functionality.

Git hooks must not automatically amend commits or create additional commits.

Continuous integration workflows that verify changelog consistency must have access to the relevant Git history and release tags.

Changelog verification must use a consistent git-cliff configuration and tool version.

Automatic generation and verification mechanisms must not modify Git history, create release tags, or publish workspace crates without explicit release authorization.

### Source of Truth

The responsibilities of changelog-related resources are defined as follows:

| Resource             | Responsibility                           |
| -------------------- | ---------------------------------------- |
| Git commit history   | Source of completed change information.  |
| Conventional Commits | Structured classification of changes.    |
| Git release tags     | Released version boundaries.             |
| `cliff.toml`         | Changelog generation rules.              |
| `CHANGELOG.md`       | Generated human-readable change history. |
| `Cargo.toml`         | Workspace package version declaration.   |

The changelog must describe recorded changes rather than planned functionality.

Planned functionality remains documented through Product Requirements Documents.

Architectural reasoning remains documented through Architectural Decision Records.

## Alternatives Considered

### Manual Changelog Maintenance

Maintain changelog entries manually alongside implementation changes.

This approach provides complete editorial control but increases maintenance overhead and risks inconsistencies between Git history and release documentation.

### Custom Changelog Generator

Develop and maintain a project-specific changelog generation tool.

This approach provides full control over parsing and formatting but introduces additional implementation and maintenance responsibilities unrelated to Qyra's primary objectives.

### Release-Only Changelog Generation

Generate the changelog exclusively during release preparation.

This approach reduces development-time maintenance but provides less visibility into unreleased changes throughout development.

### Git-Cliff-Based Changelog Generation

Use git-cliff to generate a structured changelog from Conventional Commits and release tags.

This approach provides configurable generation, consistent formatting, component-level traceability, and compatibility with existing development conventions.

This alternative was selected.

## Consequences

### Positive

- Reduced manual changelog maintenance.
- Consistent and reproducible changelog formatting.
- Traceability between changelog entries and Git commits.
- Component-level change identification.
- Explicit visibility of breaking changes.
- Compatibility with Conventional Commits.
- Compatibility with synchronized workspace versioning.
- Improved release preparation workflows.
- Preservation of development history.

### Negative

- Requires installation and maintenance of an additional development tool.
- Changelog quality depends on meaningful commit messages.
- Generation requires access to relevant Git history and release tags.
- Configuration changes may affect previously generated changelog formatting.
- Generated changelog updates may introduce additional maintenance commits.
- Automated version calculations require review before release.
- Optional automation mechanisms introduce additional configuration requirements.

## References

- [ADR-0001: Adopt Modular Workspace](0001-adopt-modular-workspace.md)
- [ADR-0003: Adopt Capability-Based Branching](0003-adopt-capability-based-branching.md)
- [ADR-0004: Adopt Conventional Commits](0004-adopt-conventional-commits.md)
- [Git-Cliff Documentation](https://git-cliff.org/docs/)
- [Git-Cliff Configuration](https://git-cliff.org/docs/configuration/)
- [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
- [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [Git-Cliff Configuration](../../cliff.toml)
- [Workspace Changelog](../../CHANGELOG.md)
