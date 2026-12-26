//! # Model::Operation::Kind: whether a member is reached through the type or an instance.

/// Whether a member is reached through the type or an instance.
#[derive(Deserialize)]
pub(crate) enum Enum {

	/// Reached as `Type::name`.
	Static,

	/// Reached as `value.name()`.
	Instance,
}

use serde::Deserialize;
