//! Numerical algorithms implemented with explicit convergence and error
//! reporting.
//!
//! The crate currently provides scalar root-finding routines. More numerical
//! domains will be added as their shared abstractions become stable.

#![warn(missing_docs)]

/// Scalar root-finding algorithms and their shared types.
pub mod roots;
