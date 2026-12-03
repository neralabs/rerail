//! The planning and execution interface below setfix (the Class Executor plan, S1). Setfix is one executor of a
//! component's plan and the join classes another; both read what is here, and setfix re-exports it at its old paths.

/// A component's spec as values (moved from setfix's `native::setfix::spec`).
pub mod spec;
/// The order a relation's rows arrive in, carried from what its writer reads (AD-005; moved from setfix's
/// `plan::arrives`).
pub mod arrives;
