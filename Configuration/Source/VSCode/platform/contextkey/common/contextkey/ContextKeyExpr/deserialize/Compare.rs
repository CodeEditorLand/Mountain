//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Compare: expression ordering and equality
//!
//! ## Contract
//!
//! - `Cmp(A, B) -> i32`: total order matching VS Code's `ContextKeyExprType`
//!   ordering (`False`, `True`, `Defined`, `Not`, `Equals`, `NotEquals`, `And`,
//!   `Regex`, `NotRegex`, `Or`, `In`, `NotIn`, `Greater`, `GreaterEquals`,
//!   `Smaller`, `SmallerEquals`), then by key/value, then by length and
//!   elements for `And`/`Or`.
//! - `Equals(A, B) -> bool`: structural equality matching each VS Code
//!   expression's `equals` (regex flags are not compared, exactly like
//!   `ContextKeyRegexExpr.equals`).
//!
//! ## Limits
//!
//! - String ordering compares Rust `str` (UTF-8/code-point order) rather than
//!   JavaScript UTF-16 code-unit order; identical for ASCII keys/values.
//! - Mixed numeric/textual comparison operands order as equal, matching
//!   JavaScript's `<`/`>` coercions returning `false` both ways.

/// Orders two expressions like VS Code's `cmp`.
pub(crate) fn Cmp(A:&WhenExpression, B:&WhenExpression) -> i32 {

	let Rank_A = Rank(A);

	let Rank_B = Rank(B);

	if Rank_A != Rank_B {
		return if Rank_A < Rank_B { -1 } else { 1 };
	}

	match (A, B) {
		(WhenExpression::Defined(Key_A), WhenExpression::Defined(Key_B)) => {
			Cmp1(Key_A, Key_B)
		},

		(WhenExpression::Not(Inner_A), WhenExpression::Not(Inner_B)) => {
			match (Inner_A.as_ref(), Inner_B.as_ref()) {
				(
					WhenExpression::Defined(Key_A),

					WhenExpression::Defined(Key_B),
				) => Cmp1(Key_A, Key_B),

				(
					WhenExpression::Matches(Key_A, Pattern_A, _),

					WhenExpression::Matches(Key_B, Pattern_B, _),
				) => {
					let Key_Order = Cmp1(Key_A, Key_B);

					if Key_Order != 0 {
						Key_Order
					} else {
						Cmp1(Pattern_A, Pattern_B)
					}
				},

				_ => 0,
			}
		},

		(
			WhenExpression::Equals(Key_A, Value_A),

			WhenExpression::Equals(Key_B, Value_B),
		)

		| (
			WhenExpression::NotEquals(Key_A, Value_A),

			WhenExpression::NotEquals(Key_B, Value_B),
		) => Cmp2(Key_A, Value_A, Key_B, Value_B),

		(
			WhenExpression::Matches(Key_A, Pattern_A, _),

			WhenExpression::Matches(Key_B, Pattern_B, _),
		) => {
			let Key_Order = Cmp1(Key_A, Key_B);

			if Key_Order != 0 { Key_Order } else { Cmp1(Pattern_A, Pattern_B) }
		},

		(WhenExpression::And(Parts_A), WhenExpression::And(Parts_B))

		| (WhenExpression::Or(Parts_A), WhenExpression::Or(Parts_B)) => {
			if Parts_A.len() != Parts_B.len() {
				return if Parts_A.len() < Parts_B.len() { -1 } else { 1 };
			}

			for (Left, Right) in Parts_A.iter().zip(Parts_B.iter()) {
				let Order = Cmp(Left, Right);

				if Order != 0 {
					return Order;
				}
			}

			0
		},

		(
			WhenExpression::In(Key_A, Value_A, _),

			WhenExpression::In(Key_B, Value_B, _),
		) => Cmp2(Key_A, Value_A, Key_B, Value_B),

		(
			WhenExpression::Compare(Key_A, _, Operand_A),

			WhenExpression::Compare(Key_B, _, Operand_B),
		) => {
			let Key_Order = Cmp1(Key_A, Key_B);

			if Key_Order != 0 {
				Key_Order
			} else {
				CmpOperand(Operand_A, Operand_B)
			}
		},

		_ => 0,
	}
}

/// Structural equality like each expression's `equals`.
pub(crate) fn Equals(A:&WhenExpression, B:&WhenExpression) -> bool {

	match (A, B) {
		(WhenExpression::True, WhenExpression::True)

		| (WhenExpression::False, WhenExpression::False) => true,

		(WhenExpression::Defined(Key_A), WhenExpression::Defined(Key_B)) => {
			Key_A == Key_B
		},

		(WhenExpression::Not(Inner_A), WhenExpression::Not(Inner_B)) => {
			match (Inner_A.as_ref(), Inner_B.as_ref()) {
				(
					WhenExpression::Defined(Key_A),

					WhenExpression::Defined(Key_B),
				) => Key_A == Key_B,

				(
					WhenExpression::Matches(Key_A, Pattern_A, _),

					WhenExpression::Matches(Key_B, Pattern_B, _),
				) => Key_A == Key_B && Pattern_A == Pattern_B,

				_ => false,
			}
		},

		(
			WhenExpression::Equals(Key_A, Value_A),

			WhenExpression::Equals(Key_B, Value_B),
		)

		| (
			WhenExpression::NotEquals(Key_A, Value_A),

			WhenExpression::NotEquals(Key_B, Value_B),
		) => Key_A == Key_B && Value_A == Value_B,

		(
			WhenExpression::Matches(Key_A, Pattern_A, _),

			WhenExpression::Matches(Key_B, Pattern_B, _),
		) => Key_A == Key_B && Pattern_A == Pattern_B,

		(
			WhenExpression::Compare(Key_A, Operator_A, Operand_A),

			WhenExpression::Compare(Key_B, Operator_B, Operand_B),
		) => {
			Key_A == Key_B
				&& Operator_A == Operator_B
				&& OperandEquals(Operand_A, Operand_B)
		},

		(
			WhenExpression::In(Key_A, Value_A, Negated_A),

			WhenExpression::In(Key_B, Value_B, Negated_B),
		) => Key_A == Key_B && Value_A == Value_B && Negated_A == Negated_B,

		(WhenExpression::And(Parts_A), WhenExpression::And(Parts_B))

		| (WhenExpression::Or(Parts_A), WhenExpression::Or(Parts_B)) => {
			Parts_A.len() == Parts_B.len()

				&& Parts_A
					.iter()
					.zip(Parts_B.iter())
					.all(|(Left, Right)| Equals(Left, Right))
		},

		_ => false,
	}
}

/// Type rank mirroring `ContextKeyExprType` values.
fn Rank(Expression:&WhenExpression) -> u8 {

	match Expression {
		WhenExpression::False => 0,

		WhenExpression::True => 1,

		WhenExpression::Defined(_) => 2,

		WhenExpression::Not(Inner) => {
			match Inner.as_ref() {
				WhenExpression::Matches(..) => 8,

				_ => 3,
			}
		},

		WhenExpression::Equals(..) => 4,

		WhenExpression::NotEquals(..) => 5,

		WhenExpression::And(_) => 6,

		WhenExpression::Matches(..) => 7,

		WhenExpression::Or(_) => 9,

		WhenExpression::In(_, _, false) => 10,

		WhenExpression::In(_, _, true) => 11,

		WhenExpression::Compare(_, Operator, _) => {
			match Operator {
				CompareOperator::Greater => 12,

				CompareOperator::GreaterOrEqual => 13,

				CompareOperator::Less => 14,

				CompareOperator::LessOrEqual => 15,
			}
		},
	}
}

/// `cmp1`: lexicographic key comparison.
fn Cmp1(Left:&str, Right:&str) -> i32 {

	if Left < Right {
		-1
	} else if Left > Right {
		1
	} else {
		0
	}
}

/// `cmp2`: key then string value comparison.
fn Cmp2(Key_A:&str, Value_A:&str, Key_B:&str, Value_B:&str) -> i32 {

	let Key_Order = Cmp1(Key_A, Key_B);

	if Key_Order != 0 { Key_Order } else { Cmp1(Value_A, Value_B) }
}

/// Comparison-operand ordering (numbers numerically, text lexicographically,
/// mixed as equal).
fn CmpOperand(Left:&CompareOperand, Right:&CompareOperand) -> i32 {

	match (Left, Right) {
		(CompareOperand::Number(Left), CompareOperand::Number(Right)) => {
			if Left < Right {
				-1
			} else if Left > Right {
				1
			} else {
				0
			}
		},

		(CompareOperand::Text(Left), CompareOperand::Text(Right)) => {
			Cmp1(Left, Right)
		},

		_ => 0,
	}
}

/// Operand equality for `Compare::Equals`.
fn OperandEquals(Left:&CompareOperand, Right:&CompareOperand) -> bool {

	match (Left, Right) {
		(CompareOperand::Number(Left), CompareOperand::Number(Right)) => {
			Left == Right
		},

		(CompareOperand::Text(Left), CompareOperand::Text(Right)) => {
			Left == Right
		},

		_ => false,
	}
}

use super::Contract::{
	CompareOperand::ContractCompareOperand as CompareOperand,
	CompareOperator::ContractCompareOperator as CompareOperator,
	WhenExpression::ContractWhenExpression as WhenExpression,
};
