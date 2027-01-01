//! # LibraryMountain::Tables::EffectClaims: effect claims projected from SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - Re-exports `Surface::Projection::EffectClaims` (`All`, `Claimed`,
//!   `Claimed_Exact`, `Matches`, `Domain`): every claim lookup is projected
//!   from the canonical `SurfaceDescriptor` rows of kind `Effect`; no claim
//!   table is stored or generated.
//! - The superseded generated `EffectClaims` table and its Mountain Build
//!   emitter are deleted.
//!
//! ## Limits
//!
//! - Projection only; descriptor derivation lives in
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor`.

pub use crate::Surface::Projection::EffectClaims::{
	All,
	Claimed,
	Claimed_Exact,
	Domain,
	Matches,
};
