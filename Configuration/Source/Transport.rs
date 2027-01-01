//! # LibraryMountain::Transport: renderer transport seam
//!
//! ## Contract
//!
//! - Declares the transport-neutral renderer seam: `RendererAdapter` owns the
//!   `RendererTransport::ContractRendererTransport` trait, the Tauri and gRPC
//!   transport implementations, the central `DispatchRendererMethod::Fn` path
//!   and the `Emit::Fn` port.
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
