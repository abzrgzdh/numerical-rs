/// Information produced by a root-finding attempt.
///
/// A [`RootReport`] is returned on success and is included in
/// [`RootError::MaxIterations`](super::error::RootError::MaxIterations) when
/// the iteration budget is exhausted.
#[derive(Debug, Clone, Copy)]
pub struct RootReport {
    /// The algorithm's best root estimate.
    pub root: f64,
    /// The absolute residual, `|f(root)|`.
    pub residual: f64,
    /// Number of completed algorithm iterations.
    pub iterations: usize,
    /// Number of calls to user-supplied functions, including a derivative when
    /// the algorithm requires one.
    pub function_evaluations: usize,
}
