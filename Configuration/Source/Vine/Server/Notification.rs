//! # LibraryMountain::Vine::Server::Notification: Mountain-local atoms
//!
//! ## Contract
//!
//! - Declares the Mountain-local notification children: `Support` (an empty
//!   path-preserving placeholder), `OutputChannelCoalesce` (renderer-emitter
//!   shim) and `TerminalEnvironmentCollection` (in-memory registry dispatcher).
//! - `MUST NOT` hold a definition of its own: this is a schema index.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their logic, and
//!   other notification methods call canonical Vine atoms directly.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Path-preserving placeholder for canonical Vine support helpers.
pub mod Support;

/// Output channel coalescing shim over `TauriRendererEmitter`.
pub mod OutputChannelCoalesce;

/// Terminal environment collection registry dispatcher.
pub mod TerminalEnvironmentCollection;
