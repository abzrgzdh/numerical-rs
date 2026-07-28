use super::report::RootReport;
use std::fmt;

/// Errors returned by scalar root-finding algorithms.
#[derive(Debug, Clone, Copy)]
pub enum RootError {
    /// At least one configured tolerance was zero, negative, NaN, or infinite.
    InvalidTolerance,
    /// A supplied input value was NaN or infinite.
    NonFiniteInput,
    /// The user-supplied function returned NaN or infinity.
    NonFiniteFunctionValue,
    /// An algorithm-generated iterate became NaN or infinite.
    NonFiniteIterate,
    /// The derivative evaluated to exactly zero, so a Newton step is undefined.
    ZeroDerivative,
    /// The supplied interval does not contain a sign change.
    NotBracketed,
    /// The solver used its complete iteration budget without converging.
    MaxIterations(RootReport),
}

impl fmt::Display for RootError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => {
                write!(
                    formatter,
                    "root-finding tolerances must be finite and positive"
                )
            }
            Self::NonFiniteInput => write!(formatter, "root-finding inputs must be finite"),
            Self::NonFiniteFunctionValue => {
                write!(formatter, "the root function returned a non-finite value")
            }
            Self::NonFiniteIterate => write!(formatter, "a root-finding iterate became non-finite"),
            Self::ZeroDerivative => write!(formatter, "the derivative evaluated to zero"),
            Self::NotBracketed => write!(formatter, "the interval does not bracket a root"),
            Self::MaxIterations(report) => write!(
                formatter,
                "root finder did not converge after {} iterations (estimate: {}, residual: {})",
                report.iterations, report.root, report.residual
            ),
        }
    }
}

impl std::error::Error for RootError {}
