//! # LibraryMountain::Transport::RendererAdapter::Operations: transport operations
//!
//! ## Contract
//!
//! - Declares the transport operations: `Active`, `Bind`,
//!   `DispatchRendererMethod`, `Emit`, `EmitOn` and `Install`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

/// Active transport lookup.
pub mod Active;

/// Lazy Tauri transport bind.
pub mod Bind;

/// Central renderer dispatch path.
pub mod DispatchRendererMethod;

/// Transport-only emit port.
pub mod Emit;

/// Single emit entry for every emitter site.
pub mod EmitOn;

/// Explicit transport installation.
pub mod Install;
