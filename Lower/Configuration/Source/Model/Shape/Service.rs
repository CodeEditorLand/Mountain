//! # Model::Shape::Service: one service identity.

use serde::Deserialize;

/// One service identity.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// The identity string the dependency graph looks up.
	pub(crate) Identity:String,

	/// The contract the decorator was parameterised with.
	pub(crate) Contract:String,
}
