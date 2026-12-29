//! # LibraryMountain::IPC::ReactorCoverage::Water: read-only Water RPC table queries
//!
//! ## Contract
//!
//! - `ExtHostMethod::Fn(command)` MUST be true when `command` resolves to a
//!   generated Water `Method` row whose `Side` is `ExtHost`.
//! - `MountainMethod::Fn(command)` MUST be true when `command` resolves to a
//!   generated Water `Method` row whose `Side` is `MainThread`.
//! - `MountainDispatch::Fn(command)` MUST be true when `command` resolves to a
//!   `MainThread` method row that also has a generated `Dispatch_Method` row
//!   (or directly to a generated `Dispatch` row when no method row exists).
//! - `Gap::Fn(command)` MUST return the `(Shape, Reason)` of the generated
//!   `Gap` row for a gap shape, or `None`.
//! - Every function MUST return `false`/`None` when the `Surface_Generated`
//!   feature is off, so the module compiles without the generated tree.
//!
//! ## Limits
//!
//! - Queries are linear scans over the generated tables on the fallback path
//!   only; nothing is cached or mutated.
//! - Matching accepts Water-shaped spellings only: the exact
//!   `ExtHostRPC/<Shape>/$<method>` surface, `<Shape>.$<method>`,
//!   `<Shape>:<method>`, a `$<method>` spelling, or a bare method name with no
//!   separator. Ordinary Wind `namespace:method` wires never match by bare
//!   method name alone.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtHostMethod;

pub mod Gap;

pub mod MountainDispatch;

pub mod MountainMethod;

#[cfg(feature = "Surface_Generated")]
mod Match;
