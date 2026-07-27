# Testing

## `cargo test`

It runs:

- Unit tests (`#[test]`) inside files under `src/`
- Integration tests under `tests/`
- Doc tests in documentation comments (`///`)

Cargo compiles each file in `tests/` as a separate crate and runs any functions
marked `#[test]`.

You can run only one integration test file:

```sh
cargo test --test roots
```

or one specific test:

```sh
cargo test cubic_root
```

or show `println` output:

```sh
cargo test -- --nocapture
```

The last one is extremely useful while developing numerical code.

## Testing strategy

Numerical software needs different tests than normal software.

### 1. Known solutions

Example:

$$
x^2 − 2 = 0
$$

Known answer: $\sqrt{2}$


Test:

```
assert!(
    (root - 2f64.sqrt()).abs() < 1e-10
);
```

### 2. Convergence tests

Check:

- residual decreases
- iteration count reasonable

### 3. Failure tests

Example:

$$
x^2 + 1
$$

No real root.

Expected:

```
Err(...)
```

### 4. Regression tests

Every bug you fix becomes a test.

This is extremely important for numerical code.
