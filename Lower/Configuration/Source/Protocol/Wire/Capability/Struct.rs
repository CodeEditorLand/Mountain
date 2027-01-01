//! # Protocol::Wire::Capability::TableCapability: one wire name and what it represents.

/// One wire name, what it represents, and where that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireCapability {
	/// The wire name Mountain implements.
	pub Wire: String,

	/// The provider kind.
	pub Kind: String,

	/// The upstream method, when exactly one candidate was found.
	pub API: Option<String>,

	/// `path:line`, when a candidate was found.
	pub Evidence: Option<String>,
}
