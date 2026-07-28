use super::error::RootError;
use super::options::SolverOptions;
use super::report::RootReport;

/// Finds a root with the Newton-Raphson method.
///
/// Starting from `initial_guess`, this method repeatedly applies
/// `x - f(x) / f'(x)`. Newton-Raphson can converge rapidly near a simple root,
/// but it does not bracket the root and can fail when the derivative is zero or
/// when an iterate becomes non-finite.
///
/// The solver stops when it finds an exact floating-point root or when the
/// Newton step is at most `abs_tolerance + rel_tolerance * |next_x|`.
///
/// # Errors
///
/// Returns [`RootError::NonFiniteInput`] for a non-finite initial guess,
/// [`RootError::InvalidTolerance`] for invalid options,
/// [`RootError::NonFiniteFunctionValue`] if `f` or `df` evaluates to NaN or
/// infinity, [`RootError::ZeroDerivative`] for an exact zero derivative,
/// [`RootError::NonFiniteIterate`] if the Newton update cannot be represented,
/// and [`RootError::MaxIterations`] when the iteration budget is exhausted.
pub fn newton_raphson<F, DF>(
    f: F,
    df: DF,
    initial_guess: f64,
    options: SolverOptions,
) -> Result<RootReport, RootError>
where
    F: Fn(f64) -> f64,
    DF: Fn(f64) -> f64,
{
    // Validate inputs before invoking user code.
    if !initial_guess.is_finite() {
        return Err(RootError::NonFiniteInput);
    }

    if !options.is_valid() {
        return Err(RootError::InvalidTolerance);
    }

    let mut x = initial_guess;
    let mut fx = f(x);
    let mut function_evaluations = 1;
    if !fx.is_finite() {
        return Err(RootError::NonFiniteFunctionValue);
    }

    // Exact equality is a safe, unit-independent success condition. Position
    // tolerances are applied to Newton steps below, not to function residuals.
    if fx == 0.0 {
        return Ok(RootReport {
            root: x,
            residual: 0.0,
            iterations: 0,
            function_evaluations,
        });
    }

    // Each iteration evaluates the derivative at the current estimate and the
    // function at the next estimate.
    for iterations in 1..=options.max_iterations {
        let dfx = df(x);
        function_evaluations += 1;
        if !dfx.is_finite() {
            return Err(RootError::NonFiniteFunctionValue);
        }
        if dfx == 0.0 {
            return Err(RootError::ZeroDerivative);
        }

        let step = fx / dfx;
        let next_x = x - step;
        if !next_x.is_finite() {
            return Err(RootError::NonFiniteIterate);
        }

        let next_fx = f(next_x);
        function_evaluations += 1;
        if !next_fx.is_finite() {
            return Err(RootError::NonFiniteFunctionValue);
        }

        let step_tolerance = options.abs_tolerance + options.rel_tolerance * next_x.abs();
        if next_fx == 0.0 || step.abs() <= step_tolerance {
            return Ok(RootReport {
                root: next_x,
                residual: next_fx.abs(),
                iterations,
                function_evaluations,
            });
        }

        x = next_x;
        fx = next_fx;
    }

    Err(RootError::MaxIterations(RootReport {
        root: x,
        residual: fx.abs(),
        iterations: options.max_iterations,
        function_evaluations,
    }))
}
