//! # Model::Operation::Instruction: one lowered step of an operation body.

/// One lowered step of an operation body.
#[derive(Deserialize)]
#[serde(tag = "Kind")]
pub(crate) enum OperationInstruction {
	/// Return one expression.
	Return {
		/// The returned expression.
		Value: Expression,
	},

	/// Bind one expression to a local name.
	Let {
		/// The bound name.
		Name: String,

		/// The bound value.
		Value: Expression,

		/// Whether a later statement assigns to the name.
		#[serde(default)]
		Mutable: bool,
	},

	/// Declare one local without a value.
	Declare {
		/// The declared name.
		Name: String,

		/// The projected type from the annotation.
		Type: String,
	},

	/// Assign to a local declared earlier.
	Assign {
		/// The assigned name.
		Name: String,

		/// The assigned value.
		Value: Expression,
	},

	/// Branch on one expression.
	If {
		/// The condition.
		Condition: Expression,

		/// The steps taken when it holds.
		Then: Vec<OperationInstruction>,

		/// The steps taken when it does not.
		Otherwise: Vec<OperationInstruction>,
	},

	/// Append one value to an array.
	Push {
		/// The array being appended to.
		Target: Expression,

		/// The value appended.
		Value: Expression,
	},

	/// Repeat while one expression holds.
	While {
		/// The condition, re-evaluated before each iteration.
		Condition: Expression,

		/// The steps of one iteration.
		Body: Vec<OperationInstruction>,
	},
}

use serde::Deserialize;

use crate::Model::Expression::Expression::ExpressionExpression as Expression;
