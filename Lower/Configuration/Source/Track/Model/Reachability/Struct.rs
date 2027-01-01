//! # Track::Model::Reachability::Struct: one operation whose reachability is not the default.

/// One operation whose reachability is not the default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelReachability {
	/// The domain that implements the operation.
	pub Domain: String,

	/// The operation.
	pub Operation: String,

	/// `Shadowed` or `Unresolved`.
	pub State: String,

	/// The earlier domain responsible.
	pub By: String,
}
