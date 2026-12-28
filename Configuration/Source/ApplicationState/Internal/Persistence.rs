//! # LibraryMountain::ApplicationState::Internal::Persistence: memento storage binding
//!
//! ## Contract
//!
//! - `MUST` declare `MementoStore`, the Mountain memento schema binding over
//!   the shared `Hosted::Persistence::Store` owner. All memento record
//!   serialization, versioning, migration, corruption backup, atomic writes,
//!   shared per-path ordering and debounced flushing live in the Hosted owner;
//!   this module binds the `"memento"` schema and maps errors for Mountain
//!   consumers.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `MementoStore` owns the binding
//!   and the Hosted owner owns all persistence mechanics.

/// Mountain memento schema binding over `Hosted::Persistence`.
pub mod MementoStore;
