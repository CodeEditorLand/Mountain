//! # Lowering::Operation::Name: the consumer's spelling of one operation.

/// The consumer's spelling of one operation.
///
/// A static becomes a free function, so a name that two types share must be
/// qualified by its type. Only the colliding names are qualified: the rest
/// keep the plain spelling every existing caller uses.
pub(crate) fn Fn(
	Operation: &Operation,

	Owner: &str,

	Context: &Context<'_>,
) -> String {
	let Name = Snake(&Operation.Name);

	match (&Operation.Kind, Context.Collide.contains(&Name)) {
		(Kind::Static, true) => format!("{}_{Name}", Snake(Owner)),

		_ => Name,
	}
}

use crate::{
	Lowering::{
		Contract::Context::ContractContextRow as Context,
		Type::Snake::Fn as Snake,
	},
	Model::Operation::{
		Kind::OperationKindEnum as Kind,
		Operation::OperationOperationRow as Operation,
	},
};
