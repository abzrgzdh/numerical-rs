# Contributing to numerical-rs

Thank you for contributing. This project prioritizes correctness, clear
contracts, and numerical stability over the number of algorithms it exposes.

## Before starting work

Open an issue or discuss substantial API changes before implementing them.
Keep each change focused: do not mix an algorithm, unrelated refactoring, and
formatting-only changes in one pull request.

## Numerical code expectations

- Define the algorithm's mathematical assumptions and convergence criterion.
- Validate dimensions, bounds, tolerances, and non-finite values at public API
  boundaries.
- Use explicit result reports for iteration counts, residuals, and other
  relevant work metrics.
- Prefer stable formulas; document a non-obvious numerical choice with a short
  comment explaining why it is needed.
- Return typed errors instead of printing, panicking, or silently accepting an
  invalid input.

## Public API and documentation

Use Rustdoc (`///`) for every public module, type, field, enum variant, and
function. Start with a concise summary. For fallible algorithms, include an
`# Errors` section; document assumptions, units, stopping criteria, and error
guarantees where applicable. Reserve ordinary comments (`//`) for
implementation rationale and invariants.

## Tests and checks

Add tests for normal use, boundaries, invalid inputs, non-finite values, and
regressions. For iterative algorithms, test both successful convergence and
exhausted iteration budgets.

Run these checks before opening a pull request:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps
```

## Version control and releases

Use a short-lived branch for a focused change. Prefer names such as
`feat/brent-root-solver`, `fix/bisection-overflow`, or `docs/contributing`.
Keep `main` releasable: do not force-push it and do not mix unrelated work into
one pull request.

### Commits

Write commit subjects in the imperative mood and make each commit a coherent,
buildable change. This project uses Conventional Commit-style prefixes:

- `feat:` for a user-visible capability;
- `fix:` for a bug correction;
- `docs:` for documentation-only work;
- `test:` for tests-only work;
- `refactor:` for behavior-preserving restructuring; and
- `chore:` for tooling or repository maintenance.

Add a commit body when the numerical rationale, API impact, or validation is
not obvious from the subject. Do not use temporary "WIP" commits in a pull
request's final history.

### Merge and rebase policy

Before opening or updating a pull request, rebase your own branch onto the
latest `main` if doing so is safe. Do not rebase a branch that other people are
actively using. If a rebased personal branch was already pushed, update it only
with `git push --force-with-lease`; never use `--force` and never force-push
`main`.

Use squash merges for ordinary pull requests so `main` receives one clear,
reviewed commit per focused change. Preserve individual commits only when each
one is independently useful to future debugging or review.

### Versions and tags

`Cargo.toml` is the source of truth for the crate version. While the project is
pre-1.0, use `0.x.y`: increment `y` for compatible fixes and increment `x` for
new public API or breaking API changes. After the public API is intentionally
stabilized, follow Semantic Versioning strictly: patch for fixes, minor for
backwards-compatible features, and major for breaking changes.

Create an annotated Git tag for every release after updating the crate version:

```sh
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin v0.1.0
```

The tag name must match the `Cargo.toml` version with a `v` prefix. Maintain a
release note or changelog entry describing user-visible changes before tagging.

### Cargo.lock

Commit `Cargo.lock` whenever Cargo changes it. Do not edit the file by hand:
update dependencies with Cargo, review the resulting lockfile change, and run
the full check suite before committing it. If a code change does not modify
`Cargo.lock`, do not create a lockfile-only update just to include one.

For intentional dependency updates, use a focused commit such as
`chore(deps): update <crate>`. This gives each revision a reproducible
dependency graph and makes dependency-related regressions easier to bisect.

## AI-assisted contributions

AI-assisted work is welcome, but the human contributor is responsible for
understanding, testing, reviewing, and licensing the contribution. Disclose
material AI assistance in the pull request description or commit message so
reviewers have accurate provenance.
