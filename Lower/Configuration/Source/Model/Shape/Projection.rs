//! # Model::Shape::Projection: one selected source module, as the consumer reads it.

/// One selected source module, as the consumer reads it.
#[derive(Deserialize)]
pub(crate) struct ShapeProjection {
	/// The schema the producer wrote.
	pub(crate) Schema: String,

	/// The selected types.
	pub(crate) Module: Module,
}

use serde::Deserialize;

use super::Module::ShapeModule as Module;
