# Qyra Documentation

This directory contains the product requirements, architectural decisions, and development conventions governing the Qyra SQL toolkit.

## Documentation Structure

| Directory             | Description                            |
| --------------------- | -------------------------------------- |
| [adr/](adr/README.md) | Architectural Decision Records (ADRs). |
| [prd/](prd/README.md) | Product Requirements Documents (PRDs). |

## Documentation Principles

- Documentation evolves alongside implementation.
- Requirements are established before implementation.
- Significant architectural decisions are explicitly recorded.
- Public APIs are documented from the beginning.
- Documentation remains concise, accurate, and relevant.
- Documentation must reflect actual implementation.

## Product Requirements

Product Requirements Documents define what Qyra intends to achieve, including its objectives, requirements, constraints, and acceptance criteria.

PRDs are living documents and must be updated whenever requirements change.

See the [PRD guidelines](prd/README.md).

## Architectural Decisions

Architectural Decision Records document significant architectural decisions, their context, considered alternatives, and consequences.

Accepted ADRs are preserved as historical records. Decisions that change must be superseded by subsequent ADRs.

See the [ADR guidelines](adr/README.md).

## Source Code Documentation

All Rust source files must begin with concise module-level documentation using `//!`.

Public types, traits, functions, and methods should include appropriate documentation using `///`.

Documentation should describe behavior, contracts, and constraints rather than merely restating implementation details.

Include the following sections whenever applicable:

- `# Examples`
- `# Errors`
- `# Panics`
- `# Safety`

Usage examples should be executable documentation tests whenever practical.

## Development Standards

- Prefer clean, readable, and maintainable code.
- Establish naming conventions before implementation.
- Include unit tests whenever practical.
- Include usage examples whenever applicable.
- Follow workspace Rust, Rustdoc, and Clippy lint configurations.
- Preserve crate responsibilities and architectural boundaries.
- Avoid unnecessary dependencies and premature abstractions.
- Keep implementation and documentation consistent.

## Development Workflow

1. Establish or update the relevant PRD.
2. Identify significant architectural decisions.
3. Record and approve relevant ADRs.
4. Establish module boundaries and naming conventions.
5. Implement functionality with documentation and tests.
6. Verify formatting, linting, tests, and documentation.
7. Update requirement acceptance criteria.
8. Merge completed work into `develop`.

## Version Control

Qyra follows a lightweight Git Flow strategy with two permanent branches:

- `main` — stable, release-ready code.
- `develop` — integration of completed development work.

Temporary branches follow the convention:

`<type>/<scope>/<description>`

Branches are organized around logical capabilities rather than individual files.

Completed development branches are integrated using merge commits to preserve their commit history.

All commits follow [Conventional Commits](https://www.conventionalcommits.org/).

## Changelog

The project changelog is automatically generated from Git commit history using [git-cliff](https://git-cliff.org/).

The root `CHANGELOG.md` must not be maintained manually.

## References

- [Project README](../README.md)
- [Changelog](../CHANGELOG.md)
- [Architectural Decision Records](adr/README.md)
- [Product Requirements Documents](prd/README.md)
