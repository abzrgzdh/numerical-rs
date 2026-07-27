# Instructions for AI-assisted contributions

This repository accepts AI-assisted contributions. AI assistance does not
replace maintainer review or the validation requirements in `CONTRIBUTING.md`.

When modifying numerical code:

- Preserve public API compatibility unless the change explicitly intends to
  break it.
- Validate inputs and non-finite floating-point values before relying on them.
- State convergence criteria, iteration limits, and function-evaluation
  accounting explicitly.
- Prefer numerically stable formulations and document non-obvious stability
  choices with concise comments.
- Add regression tests for every fixed bug and edge-case tests for new failure
  modes.
- Document every public item with Rustdoc, including assumptions and errors.
- Run `cargo fmt --check`, `cargo test`,
  `cargo clippy --all-targets --all-features -- -D warnings`, and
  `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` before handing off work.

For transparency, contributors should disclose material AI assistance in the
pull request description or commit message. The human contributor remains
responsible for correctness, licensing, and review.
