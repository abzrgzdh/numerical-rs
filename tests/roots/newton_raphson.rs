use super::common::strict_options;
use numerical_rs::roots::error::RootError;
use numerical_rs::roots::newton_raphson::newton_raphson;
use numerical_rs::roots::options::SolverOptions;
use std::cell::Cell;

#[test]
fn converges_for_a_cubic_and_counts_both_callables() {
    let function_calls = Cell::new(0);
    let derivative_calls = Cell::new(0);
    let report = newton_raphson(
        |x| {
            function_calls.set(function_calls.get() + 1);
            x * x * x - 2.0
        },
        |x| {
            derivative_calls.set(derivative_calls.get() + 1);
            3.0 * x * x
        },
        1.0,
        strict_options(),
    )
    .unwrap();

    let expected = 2f64.powf(1.0 / 3.0);
    assert!((report.root - expected).abs() <= 1e-12);
    assert_eq!(
        report.residual,
        (report.root * report.root * report.root - 2.0).abs()
    );
    assert_eq!(
        report.function_evaluations,
        function_calls.get() + derivative_calls.get()
    );
    assert_eq!(report.function_evaluations, 1 + 2 * report.iterations);
}

#[test]
fn accepts_an_exact_initial_root_without_calling_derivative() {
    let derivative_calls = Cell::new(0);
    let report = newton_raphson(
        |x| x - 1.0,
        |_| {
            derivative_calls.set(derivative_calls.get() + 1);
            0.0
        },
        1.0,
        strict_options(),
    )
    .unwrap();

    assert_eq!(report.root, 1.0);
    assert_eq!(report.residual, 0.0);
    assert_eq!(report.iterations, 0);
    assert_eq!(report.function_evaluations, 1);
    assert_eq!(derivative_calls.get(), 0);
}

#[test]
fn rejects_a_zero_derivative() {
    let error = newton_raphson(|x| x * x + 1.0, |_| 0.0, 0.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::ZeroDerivative));
}

#[test]
fn rejects_non_finite_values_and_iterates() {
    let error = newton_raphson(|_| 1.0, |_| f64::NAN, 0.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NonFiniteFunctionValue));

    let error =
        newton_raphson(|_| f64::MAX, |_| f64::MIN_POSITIVE, 0.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NonFiniteIterate));
}

#[test]
fn reports_iteration_exhaustion() {
    let options = SolverOptions {
        max_iterations: 1,
        ..strict_options()
    };
    let error = newton_raphson(|x| x * x - 2.0, |x| 2.0 * x, 1.0, options).unwrap_err();

    let RootError::MaxIterations(report) = error else {
        panic!("expected a maximum-iterations error");
    };
    assert_eq!(report.iterations, 1);
    assert_eq!(report.function_evaluations, 3);
    assert!(report.residual.is_finite());
    assert!(report.residual >= 0.0);
}
