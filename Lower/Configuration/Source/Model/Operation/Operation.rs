//! # Model::Operation::Operation: one member of the selected type.

/// One member of the selected type.
#[derive(Deserialize)]
pub(crate) struct OperationOperationRow {
	/// The member name, in upstream spelling.
	pub(crate) Name: String,

	/// Whether the consumer emits an associated function or a method.
	pub(crate) Kind: Kind,

	/// The parameters.
	pub(crate) Parameter: Vec<Parameter>,

	/// The projected return type.
	pub(crate) Return: String,

	/// The lowered body, or `None` when `Unsupported` says why not.
	pub(crate) Body: Option<Vec<Instruction>>,

	/// The operation's type parameters, in source order.
	#[serde(default)]
	pub(crate) TypeParameter: Vec<String>,

	/// The base type this operation is inherited from, when it is.
	pub(crate) Delegate: Option<String>,

	/// Why this member was not lowered.
	pub(crate) Unsupported: Option<String>,
}

use serde::Deserialize;

use super::{
	Instruction::OperationInstruction as Instruction,
	Kind::OperationKindEnum as Kind,
};
use crate::Model::Shape::Parameter::ShapeParameter as Parameter;
