use numerical_rs::roots::error::RootError;
use numerical_rs::roots::newton_raphson::newton_raphson;
use numerical_rs::roots::options::SolverOptions;

fn f(x: f64) -> f64 {
    x * x * x - 2.0
}

fn df(x: f64) -> f64 {
    3.0 * x * x
}

fn main() -> Result<(), RootError> {
    let tol = 1e-10;
    let x0 = 1.0;
    let max_iter: usize = 100;

    let options = SolverOptions {
        abs_tolerance: tol,
        rel_tolerance: tol,
        max_iterations: max_iter,
    };

    let report = newton_raphson(f, df, x0, options)?;
    let expected = 2f64.powf(1.0 / 3.0);

    println!("expected = {expected}");
    println!("computed = {}", report.root);
    println!("function evaluations = {}", report.function_evaluations);
    Ok(())
}
