use numerical_rs::roots::bisection::bisection;
use numerical_rs::roots::error::RootError;
use numerical_rs::roots::options::SolverOptions;

fn main() -> Result<(), RootError> {
    let tol = 1e-10;
    let a = 1.0;
    let b = 2.0;
    let max_iter: usize = 100;

    let options = SolverOptions {
        abs_tolerance: tol,
        rel_tolerance: tol,
        max_iterations: max_iter,
    };

    let report = bisection(|x| x * x * x - 2.0, a, b, options)?;
    let expected = 2f64.powf(1.0 / 3.0);

    println!("expected = {expected}");
    println!("computed = {}", report.root);
    println!("function evaluations = {}", report.function_evaluations);
    Ok(())
}
