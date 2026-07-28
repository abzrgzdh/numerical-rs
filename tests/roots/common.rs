use numerical_rs::roots::options::SolverOptions;

pub(crate) fn strict_options() -> SolverOptions {
    SolverOptions {
        abs_tolerance: 1e-12,
        rel_tolerance: 1e-12,
        max_iterations: 100,
    }
}
