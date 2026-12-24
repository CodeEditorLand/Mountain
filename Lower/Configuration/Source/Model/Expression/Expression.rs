//! # Model::Expression::Expression: one lowered expression.

use serde::Deserialize;

use super::Arithmetic::Enum as Arithmetic;
use super::Comparison::Enum as Comparison;
use super::Intrinsic::Enum as Intrinsic;
use super::Logic::Enum as Logic;
use super::RecordField::Struct as RecordField;

/// One lowered expression.
#[derive(Deserialize)]
#[serde(tag = "Kind")]
pub(crate) enum Enum {
	/// `target.name`
	Member {
		/// The value the field is read from.
		Target:Box<Enum>,

		/// The field name.
		Name:String,
	},

	/// One of this operation's parameters.
	Local {
		/// The parameter name.
		Name:String,
	},

	/// The receiver of an instance operation.
	This,

	/// A boolean constant.
	Boolean {
		/// The constant's value.
		Value:bool,
	},

	/// The absent value.
	Null,

	/// A numeric constant.
	Number {
		/// The constant's value.
		Value:i64,
	},

	/// A string constant.
	Text {
		/// The constant's value.
		Value:String,
	},

	/// Join two values as text.
	Concat {
		/// The left operand.
		Left:Box<Enum>,

		/// The right operand.
		Right:Box<Enum>,
	},

	/// Build a record from named fields.
	Record {
		/// The fields, in source order.
		Field:Vec<RecordField>,
	},

	/// Add, subtract or multiply two numbers.
	Arithmetic {
		/// Which operation.
		Operator:Arithmetic,

		/// The left operand.
		Left:Box<Enum>,

		/// The right operand.
		Right:Box<Enum>,
	},

	/// Coerce a number to a signed 32-bit integer.
	Int32Coerce {
		/// The coerced value.
		Value:Box<Enum>,
	},

	/// `!value` over a boolean.
	Not {
		/// The negated value.
		Value:Box<Enum>,
	},

	/// `!value` over an optional value.
	IsNone {
		/// The tested value.
		Value:Box<Enum>,
	},

	/// `Some(value)`.
	Some {
		/// The wrapped value.
		Value:Box<Enum>,
	},

	/// Read a field through a presence check.
	Narrowed {
		/// The optional value being narrowed.
		Value:Box<Enum>,

		/// The field read after the check.
		Name:String,
	},

	/// The element count of an array: `target.length`.
	Length {
		/// The array whose count is read.
		Target:Box<Enum>,
	},

	/// Invoke a value: `callee(argument, ..)`.
	Invoke {
		/// The value being called.
		Callee:Box<Enum>,

		/// The arguments, in source order.
		Argument:Vec<Expression>,
	},

	/// Compare two expressions.
	Compare {
		/// Which comparison.
		Operator:Comparison,

		/// The left operand.
		Left:Box<Enum>,

		/// The right operand.
		Right:Box<Enum>,
	},

	/// Combine two booleans.
	Logic {
		/// Which connective.
		Operator:Logic,

		/// The left operand.
		Left:Box<Enum>,

		/// The right operand.
		Right:Box<Enum>,
	},

	/// Invoke one realised static operation of this projection.
	Call {
		/// The type that declares it.
		Target:String,

		/// The operation name.
		Method:String,

		/// The arguments.
		Argument:Vec<Expression>,
	},

	/// Invoke a realised instance operation on the receiver.
	Method {
		/// The operation name.
		Name:String,

		/// The arguments.
		Argument:Vec<Expression>,
	},

	/// Call one qualified intrinsic.
	Intrinsic {
		/// Which intrinsic.
		Intrinsic:Intrinsic,

		/// The arguments.
		Argument:Vec<Expression>,
	},

	/// Construct the selected type from its fields.
	Construct {
		/// The type being constructed.
		Type:String,

		/// The field values, in the projected field order.
		Argument:Vec<Expression>,
	},
}
