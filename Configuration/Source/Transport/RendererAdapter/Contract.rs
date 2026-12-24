//! # LibraryMountain::Transport::RendererAdapter::Contract: renderer seam types
//!
//! ## Contract
//!
//! - Declares the seam contract types: `RendererTransport`, `GrpcEmitter`,
//!   `Port` and `PortSlot`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one type or
//!   process-wide slot.

/// Renderer event sink attached while a renderer stream is open.
pub mod GrpcEmitter;

/// Process-wide active renderer transport.
pub mod Port;

/// Lazy accessor for the process-wide port slot.
pub mod PortSlot;

/// The renderer link seam trait.
pub mod RendererTransport;
