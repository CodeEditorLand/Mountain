//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Negate: logical negation of a normalized expression
//!
//! ## Contract
//!
//! - `Fn(<Expression>) -> Expression`: returns the normalized negation of a
//!   normalized expression, matching VS Code's `negate()` on every node:
//!   constants flip; `Defined` -> `!key`; `Equals` <-> `NotEquals`; `Matches`
//!   <-> `!(key =~ /pattern/flags)`; `Compare` flips the operator (`>` <->
//!   `<=`, `>=` <-> `<`); `In` flips the `not` flag; `And` negates every part
//!   into a normalized `Or`; `Or` negates every part and distributes the `And`
//!   over the `Or` terminals pairwise, exactly like `ContextKeyOrExpr.negate`.
//! - `MUST` produce a normalized expression (`Not` only around a leaf, `Or`
//!   distributed out of `And`).
//!
//! ## Limits
//!
//! - Stateless: VS Code caches the negated counterpart on each node, so
//!   `expr.negate().negate()` returns the original instance; calling this
//!   function twice re-normalizes and may keep a redundant distributed term
//!   (logically equivalent, e.g. `A && B1 || A && B2 || A && B1 && B2`).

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
			Normalize::NormalizeOr(
				{
					let Eliminated:Vec<WhenExpression> =
						Parts.iter().map(Fn).collect();

					Eliminated
				},

				true,
			)
		},

		WhenExpression::Or(Parts) => {
			// `ContextKeyOrExpr.negate`: distribute the AND over the OR
			// terminals pairwise (take the first two results each round),
			// then normalize the combined OR with the redundant-term check.
			let mut Result:Vec<WhenExpression> = Parts.iter().map(Fn).collect();

			while Result.len() > 1 {
				let Left = Result.remove(0);

				let Right = Result.remove(0);

				let LeftTerms = match Left {
					WhenExpression::Or(Items) => Items,

					Other => vec![Other],
				};

				let RightTerms = match Right {
					WhenExpression::Or(Items) => Items,

					Other => vec![Other],
				};

				let mut All:Vec<WhenExpression> = Vec::new();

				for LeftTerm in &LeftTerms {
					for RightTerm in &RightTerms {
						All.push(Normalize::NormalizeAnd(
							vec![LeftTerm.clone(), RightTerm.clone()],

							false,
						));
					}
				}

				Result.insert(0, Normalize::NormalizeOr(All, false));
			}

			Normalize::NormalizeOr(Result, true)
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
		CompareOperator::ContractCompareOperator as CompareOperator,
		WhenExpression::ContractWhenExpression as WhenExpression,
	},
	Normalize,
};
