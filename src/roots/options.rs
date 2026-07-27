/// Configuration shared by scalar root-finding algorithms.
///
/// Both tolerances must be finite and strictly positive. An algorithm uses the
/// combined position tolerance `abs_tolerance + rel_tolerance * scale`, where
/// `scale` is appropriate to its current estimate.
#[derive(Debug, Clone, Copy)]
pub struct SolverOptions {
    /// Allowed absolute error in the estimated root.
    pub abs_tolerance: f64,
    /// Allowed error relative to the magnitude of the estimated root.
    pub rel_tolerance: f64,
    /// Maximum number of algorithm iterations.
    pub max_iterations: usize,
}
