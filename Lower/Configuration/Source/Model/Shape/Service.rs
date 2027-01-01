//! # Model::Shape::Service: one service identity.

/// One service identity.
#[derive(Deserialize)]
pub(crate) struct ShapeService {
	/// The identity string the dependency graph looks up.
	pub(crate) Identity: String,

	/// The contract the decorator was parameterised with.
	pub(crate) Contract: String,
}

use serde::Deserialize;
