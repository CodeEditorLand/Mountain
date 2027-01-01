//! # LibraryMountain::Tables::MainThreadOwnership: MainThread ownership projected from SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - Re-exports `Surface::Projection::MainThreadOwnership` (`Rows()`,
//!   `Row(Method)`): every ownership lookup is projected from the canonical
//!   `SurfaceDescriptor` rows of kind `MainThreadProtocol`; no ownership table
//!   is stored or generated.
//! - The superseded `Configuration/Generated/Rest/MainThreadOwnership.rs` table
//!   and its Mountain Build emitter are deleted.
//!
//! ## Limits
//!
//! - Projection only; descriptor derivation lives in
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor`.

pub use crate::Surface::Projection::MainThreadOwnership::{Row, Rows};
