// Integration test
// It tests the public interface exactly like an external user.

use numerical_rs::roots::bisection::bisection;
use numerical_rs::roots::error::RootError;
use numerical_rs::roots::newton_raphson::newton_raphson;
use numerical_rs::roots::options::SolverOptions;
use std::cell::Cell;

fn strict_options() -> SolverOptions {
    SolverOptions {
        abs_tolerance: 1e-12,
        rel_tolerance: 1e-12,
        max_iterations: 100,
    }
}

#[test]
fn cubic_root() {
    let f = |x| x * x * x - 2.0;
    let mut a = 1.0;
    let mut b = 2.0;
    let tol = 1e-10;
    let max_iter: usize = 100;

    let options = SolverOptions {
        abs_tolerance: tol,
        rel_tolerance: tol,
        max_iterations: max_iter,
    };

    let result = bisection(f, a, b, options);
    assert!(result.is_ok(), "solver returned an error");
    match result {
        Ok(sol) => {
            let expected = 2f64.powf(1.0 / 3.0);
            let computed = sol.root;

            assert!((computed - expected).abs() < tol);
        }

        Err(err) => {
            panic!("solver failed: {:?}", err);
        }
    }

    a = 0.0;
    b = 1.0;
    let result = bisection(|x| x * x * x - 2.0, a, b, options);
    assert!(result.is_err());
}

#[test]
fn returns_an_exact_left_endpoint_root() {
    let report = bisection(|x| x - 1.0, 1.0, 3.0, strict_options()).unwrap();

    assert_eq!(report.root, 1.0);
    assert_eq!(report.residual, 0.0);
    assert_eq!(report.iterations, 0);
    assert_eq!(report.function_evaluations, 2);
}

#[test]
fn returns_an_exact_right_endpoint_root() {
    let report = bisection(|x| x - 3.0, 1.0, 3.0, strict_options()).unwrap();

    assert_eq!(report.root, 3.0);
    assert_eq!(report.residual, 0.0);
    assert_eq!(report.iterations, 0);
    assert_eq!(report.function_evaluations, 2);
}

#[test]
fn rejects_a_non_bracketing_interval() {
    let error = bisection(|x| x * x + 1.0, -1.0, 1.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NotBracketed));
}

#[test]
fn rejects_invalid_tolerances() {
    for options in [
        SolverOptions {
            abs_tolerance: 0.0,
            ..strict_options()
        },
        SolverOptions {
            abs_tolerance: -1.0,
            ..strict_options()
        },
        SolverOptions {
            abs_tolerance: f64::NAN,
            ..strict_options()
        },
        SolverOptions {
            abs_tolerance: f64::INFINITY,
            ..strict_options()
        },
        SolverOptions {
            rel_tolerance: 0.0,
            ..strict_options()
        },
        SolverOptions {
            rel_tolerance: -1.0,
            ..strict_options()
        },
        SolverOptions {
            rel_tolerance: f64::NAN,
            ..strict_options()
        },
        SolverOptions {
            rel_tolerance: f64::INFINITY,
            ..strict_options()
        },
    ] {
        let error = bisection(|x| x, -1.0, 1.0, options).unwrap_err();
        assert!(matches!(error, RootError::InvalidTolerance));
    }
}

#[test]
fn rejects_non_finite_endpoints_and_function_values() {
    let error = bisection(|x| x, f64::INFINITY, 1.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NonFiniteInput));

    let error = bisection(|_| f64::NAN, -1.0, 1.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NonFiniteFunctionValue));

    let error = bisection(
        |x| if x == 0.0 { f64::INFINITY } else { x },
        -1.0,
        1.0,
        strict_options(),
    )
    .unwrap_err();
    assert!(matches!(error, RootError::NonFiniteFunctionValue));
}

#[test]
fn reports_a_consistent_evaluation_count() {
    let calls = Cell::new(0);
    let report = bisection(
        |x| {
            calls.set(calls.get() + 1);
            x * x - 2.0
        },
        1.0,
        2.0,
        strict_options(),
    )
    .unwrap();

    // Two endpoint evaluations, then one midpoint evaluation per iteration.
    assert_eq!(report.function_evaluations, report.iterations + 2);
    assert_eq!(calls.get(), report.function_evaluations);
}

#[test]
fn reports_the_last_estimate_when_iteration_budget_is_exhausted() {
    let options = SolverOptions {
        max_iterations: 1,
        ..strict_options()
    };
    let error = bisection(|x| x * x - 2.0, 1.0, 2.0, options).unwrap_err();

    let RootError::MaxIterations(report) = error else {
        panic!("expected a maximum-iterations error");
    };
    assert_eq!(report.iterations, 1);
    assert_eq!(report.function_evaluations, 3);
    assert!(report.residual.is_finite());
    assert!(report.residual >= 0.0);
}

#[test]
fn uses_relative_tolerance_for_large_roots() {
    let root = 1_234_567.0;
    let options = SolverOptions {
        abs_tolerance: 1e-12,
        rel_tolerance: 1e-6,
        max_iterations: 100,
    };
    let report = bisection(|x| x - root, 0.0, 2_000_000.0, options).unwrap();

    assert!((report.root - root).abs() / root <= 2e-6);
    assert!(report.iterations < 40);
}

#[test]
fn midpoint_stays_finite_for_large_opposite_sign_endpoints() {
    let report = bisection(|x| x, -f64::MAX, f64::MAX, strict_options()).unwrap();

    assert_eq!(report.root, 0.0);
    assert_eq!(report.residual, 0.0);
    assert_eq!(report.function_evaluations, 3);
}

#[test]
fn newton_raphson_converges_and_counts_both_callables() {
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
fn newton_raphson_accepts_an_exact_initial_root_without_calling_derivative() {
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
fn newton_raphson_rejects_a_zero_derivative() {
    let error = newton_raphson(|x| x * x + 1.0, |_| 0.0, 0.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::ZeroDerivative));
}

#[test]
fn newton_raphson_rejects_non_finite_values_and_iterates() {
    let error = newton_raphson(|_| 1.0, |_| f64::NAN, 0.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NonFiniteFunctionValue));

    let error =
        newton_raphson(|_| f64::MAX, |_| f64::MIN_POSITIVE, 0.0, strict_options()).unwrap_err();
    assert!(matches!(error, RootError::NonFiniteIterate));
}

#[test]
fn newton_raphson_reports_iteration_exhaustion() {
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
