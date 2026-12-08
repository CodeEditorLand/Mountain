//! # Track::Provider: one language-feature registration
//!
//! ## What this is
//!
//! A wire method name, the provider kind it selects, and the helper that
//! realises the registration.
//!
//! ## Why it exists
//!
//! Thirty-four arms state one decision: the wire name and the provider kind.
//! The table is what the generator emits; `Realization` records that the
//! runtime implementation is unchanged, so a reader can tell a generated
//! dispatch table from a rewritten registration.
//!
//! ## What it refuses
//!
//! - An invented provider: the kind is read from the source, never derived from
//!   the wire name by convention.
//! - A silent default: a wire with no row is not registered.

/// One registration mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The wire method name.
	pub Wire:String,

	/// The provider kind.
	pub Provider:String,

	/// The helper that realises it.
	pub Realization:String,
}
