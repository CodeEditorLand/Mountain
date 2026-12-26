//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Negate: logical negation of a normalized expression
//!
//! ## Contract
//!
//! - `Fn(<Expression>) -> Expression`: returns the normalized negation of a
//!   normalized expression, matching VS Code's `negate()` on every node:
//!   constants flip; `Defined` -> `!key`; `Equals` <-> `NotEquals`; `Matches`
//!   <-> `!(key =~ /pattern/flags)`; `Compare` flips the operator (`>` <->
//!   `<=`, `>=` <-> `<`); `In` flips the `not` flag; `And` negates every part
//!   into a normalized `Or`; `Or` negates every part into a normalized `And`
//!   (which distributes the `And` over the `Or` terminals, matching
//!   `ContextKeyOrExpr.negate`).
//! - `MUST` produce a normalized expression (`Not` only around a leaf, `Or`
//!   distributed out of `And`).
//!
//! ## Limits
//!
//! - Double negation of a normalized expression returns the same normalized
//!   expression only up to VS Code's normalization (which is idempotent).

/// Returns the normalized negation of `Expression`.
pub(crate) fn Fn(Expression:&WhenExpression) -> WhenExpression {
	match Expression {
		WhenExpression::True => WhenExpression::False,

		WhenExpression::False => WhenExpression::True,

		WhenExpression::Defined(Key) => {
			WhenExpression::Not(Box::new(WhenExpression::Defined(Key.clone())))
		},

		WhenExpression::Not(Inner) => {
			match Inner.as_ref() {
				WhenExpression::Defined(Key) => {
					WhenExpression::Defined(Key.clone())
				},

				WhenExpression::Matches(Key, Pattern, Flags) => {
					WhenExpression::Matches(
						Key.clone(),
						Pattern.clone(),
						Flags.clone(),
					)
				},

				Other => {
					WhenExpression::Not(Box::new(Normalize::Fn(Other.clone())))
				},
			}
		},

		WhenExpression::Equals(Key, Value_) => {
			WhenExpression::NotEquals(Key.clone(), Value_.clone())
		},

		WhenExpression::NotEquals(Key, Value_) => {
			WhenExpression::Equals(Key.clone(), Value_.clone())
		},

		WhenExpression::Matches(Key, Pattern, Flags) => {
			WhenExpression::Not(Box::new(WhenExpression::Matches(
				Key.clone(),
				Pattern.clone(),
				Flags.clone(),
			)))
		},

		WhenExpression::Compare(Key, Operator, Operand) => {
			WhenExpression::Compare(
				Key.clone(),
				Flip(*Operator),
				Operand.clone(),
			)
		},

		WhenExpression::In(Key, ListKey, Negated) => {
			WhenExpression::In(Key.clone(), ListKey.clone(), !*Negated)
		},

		WhenExpression::And(Parts) => {
			let Negated:Vec<WhenExpression> = Parts.iter().map(Fn).collect();

			Normalize::NormalizeOr(Negated, true)
		},

		WhenExpression::Or(Parts) => {
			let Negated:Vec<WhenExpression> = Parts.iter().map(Fn).collect();

			Normalize::NormalizeAnd(Negated, true)
		},
	}
}

/// Negates a relational comparison operator.
fn Flip(Operator:CompareOperator) -> CompareOperator {
	match Operator {
		CompareOperator::Less => CompareOperator::GreaterOrEqual,

		CompareOperator::LessOrEqual => CompareOperator::Greater,

		CompareOperator::Greater => CompareOperator::LessOrEqual,

		CompareOperator::GreaterOrEqual => CompareOperator::Less,
	}
}

use super::{
	Contract::{
		CompareOperator::Enum as CompareOperator,
		WhenExpression::Enum as WhenExpression,
	},
	Normalize,
};
