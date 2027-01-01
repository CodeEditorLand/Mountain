//! # LibraryMountain::RPC::Generated::Dispatch: generated RPC surface classification
//!
//! ## Contract
//!
//! - `Outcome::DispatchOutcomeEnum`: result of classifying one RPC surface against the
//!   generated tables: `Handler { Handler, Dispatch }` (a shape handler row
//!   serves the surface, plus the method dispatch row when present), `Gap` (an
//!   explicit generated gap row) or `Discard` (no generated row matches;
//!   carries the reason).
//! - `Resolve::Fn(<Surface>) -> Outcome`: splits the surface with
//!   `Hosted::ExtHostRPC::Split::Fn`, returns `Gap` for a shape with an
//!   explicit gap row, resolves an exact `MainThread*Shape` method through
//!   `Find_Dispatch`, resolves a known `$method` through `METHODS`, resolves a
//!   shape surface through `HANDLERS`, and returns `Discard` for malformed or
//!   unknown surfaces.
//! - `Resolve_Method::Fn(<Shape>, <Method>) -> Outcome`: same classification
//!   for a shape/method pair, resolving dispatch rows through
//!   `Dispatch_Method`.
//! - `MUST NOT` duplicate the generated table join: splitting is delegated to
//!   `Hosted::ExtHostRPC` and every row comes from `Generated::RPC`.
//!
//! ## Limits
//!
//! - Classification only: it executes no handler and builds no payload.
//! - Gap rows win over handler rows for their shape, so the explicit gap shapes
//!   never resolve as `Handler`.
//! - Only compiled with `Surface_Generated`; the module is absent otherwise.

/// Result of classifying one RPC surface against the generated tables.
pub mod Outcome;

/// Resolves a shape-level handler row for a shape and attaches a dispatch row.
mod Resolve_Handler;

/// Classifies an exact `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>`
/// surface.
pub mod Resolve;

/// Classifies a `MainThread*Shape` or `ExtHost*Shape` method pair.
pub mod Resolve_Method;
