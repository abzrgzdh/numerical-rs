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

impl SolverOptions {
    /// Returns whether both tolerances are finite and strictly positive.
    pub fn is_valid(&self) -> bool {
        self.abs_tolerance.is_finite()
            && self.abs_tolerance > 0.0
            && self.rel_tolerance.is_finite()
            && self.rel_tolerance > 0.0
    }
}
