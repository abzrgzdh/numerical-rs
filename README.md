# numerical-rs

`numerical-rs` is a work-in-progress Rust library of numerical methods with
explicit convergence criteria, error reporting, and numerical-stability checks.

## Current functionality

The implemented scalar root-finding algorithms are bisection and
Newton-Raphson. They validate inputs and function values, report iteration and
function-evaluation counts, and use a combined absolute/relative position
tolerance.

```rust
use numerical_rs::roots::bisection::bisection;
use numerical_rs::roots::options::SolverOptions;

let options = SolverOptions {
    abs_tolerance: 1e-12,
    rel_tolerance: 1e-12,
    max_iterations: 100,
};

let report = bisection(|x| x * x - 2.0, 1.0, 2.0, options)?;
assert!((report.root - 2.0_f64.sqrt()).abs() < 1e-10);
# Ok::<(), numerical_rs::roots::error::RootError>(())
```

## Design direction

The library will be organized around mathematical operations and shared solver
contracts, rather than around a collection of unrelated functions. Root
finding is establishing the common foundation: options, reports, errors,
function-evaluation accounting, and test conventions.

Planned domains are linear algebra and solvers, numerical integration, ODE
solvers, and interpolation.

## AI assistance

Some code and documentation in this repository were developed with AI
assistance and reviewed by the project maintainer. Contributions, including
AI-assisted ones, must follow the review and verification requirements in
[CONTRIBUTING.md](CONTRIBUTING.md).

## Development

The minimum supported Rust version is 1.85. Run the checks before committing:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps
```
