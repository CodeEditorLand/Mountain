//! # LibraryMountain::Transport: renderer transport seam
//!
//! ## Contract
//!
//! - Declares the transport-neutral renderer seam: `RendererAdapter` owns the
//!   `RendererTransport` trait, the Tauri and gRPC transport implementations,
//!   the central `dispatch_renderer_method` path and the `emit` port.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its logic.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Transport-neutral renderer adapter: `RendererTransport`, central dispatch
/// and the emitter port.
pub mod RendererAdapter;
