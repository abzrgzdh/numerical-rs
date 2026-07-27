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

## AI-assisted contributions

AI-assisted work is welcome, but the human contributor is responsible for
understanding, testing, reviewing, and licensing the contribution. Disclose
material AI assistance in the pull request description or commit message so
reviewers have accurate provenance.
