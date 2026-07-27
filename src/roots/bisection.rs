use super::error::RootError;
use super::options::SolverOptions;
use super::report::RootReport;

/// Finds a root bracketed by `a` and `b` with the bisection method.
///
/// `f` must be continuous on the interval and its endpoint values must have
/// opposite signs, unless an endpoint is an exact root. The estimate is the
/// interval midpoint; its error is bounded by half the current interval width.
///
/// The solver stops when that bound is at most
/// `abs_tolerance + rel_tolerance * |midpoint|`, when it finds an exact root,
/// or when it exhausts `max_iterations`.
///
/// # Errors
///
/// Returns [`RootError::NonFiniteInput`] for non-finite endpoints,
/// [`RootError::InvalidTolerance`] for invalid options,
/// [`RootError::NonFiniteFunctionValue`] if `f` evaluates to NaN or infinity,
/// [`RootError::NotBracketed`] when the endpoint values have the same sign,
/// and [`RootError::MaxIterations`] when the iteration budget is exhausted.
pub fn bisection<F>(
    f: F,
    mut a: f64,
    mut b: f64,
    options: SolverOptions,
) -> Result<RootReport, RootError>
where
    F: Fn(f64) -> f64,
{
    // Validate inputs before invoking user code.
    if !(a.is_finite() && b.is_finite()) {
        return Err(RootError::NonFiniteInput);
    }

    if !(options.abs_tolerance.is_finite() && options.abs_tolerance > 0.0) {
        return Err(RootError::InvalidTolerance);
    }

    if !(options.rel_tolerance.is_finite() && options.rel_tolerance > 0.0) {
        return Err(RootError::InvalidTolerance);
    }

    // Evaluate each endpoint once, so function-evaluation accounting stays
    // consistent for success and failure paths.
    let mut fa = f(a);
    let fb = f(b);
    if !(fa.is_finite() && fb.is_finite()) {
        return Err(RootError::NonFiniteFunctionValue);
    }

    // Return immediately if either endpoint is an exact root.
    if fa == 0.0 {
        return Ok(RootReport {
            root: a,
            residual: fa.abs(),
            iterations: 0,
            function_evaluations: 2,
        });
    }

    if fb == 0.0 {
        return Ok(RootReport {
            root: b,
            residual: fb.abs(),
            iterations: 0,
            function_evaluations: 2,
        });
    }

    // Check the bracket without multiplying values, which could overflow.
    if fa.signum() == fb.signum() {
        return Err(RootError::NotBracketed);
    }

    // The midpoint is deliberately computed as halves. `a + (b - a) / 2.0`
    // can overflow when `a` and `b` are finite with opposite, large signs.
    let midpoint = |left: f64, right: f64| left / 2.0 + right / 2.0;
    let mut function_evaluations = 2;
    let mut last_midpoint = None;

    // Each bisection iteration makes exactly one new function evaluation.
    for iterations in 1..=options.max_iterations {
        let m = midpoint(a, b);
        let fm = f(m);
        function_evaluations += 1;
        last_midpoint = Some((m, fm));

        if !fm.is_finite() {
            return Err(RootError::NonFiniteFunctionValue);
        }

        // The root lies within half the current bracket width of the midpoint.
        // Scaling by the current estimate makes the condition meaningful for
        // large roots without making a wide initial bracket overly permissive.
        let interval_error = (b / 2.0 - a / 2.0).abs();
        let scale = m.abs();
        let x_tolerance = options.abs_tolerance + options.rel_tolerance * scale;
        if fm == 0.0 || interval_error <= x_tolerance {
            return Ok(RootReport {
                root: m,
                residual: fm.abs(),
                iterations,
                function_evaluations,
            });
        }

        if fa.signum() != fm.signum() {
            b = m;
        } else {
            a = m;
            fa = fm;
        }
    }

    // With a zero iteration budget no midpoint was evaluated. The endpoint
    // having the smaller residual is then the most informative estimate.
    let (root, residual) = match last_midpoint {
        Some((m, fm)) => (m, fm.abs()),
        None if fa.abs() <= fb.abs() => (a, fa.abs()),
        None => (b, fb.abs()),
    };
    Err(RootError::MaxIterations(RootReport {
        root,
        residual,
        iterations: options.max_iterations,
        function_evaluations,
    }))
}
