//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate: evaluate a parsed when clause
//!
//! ## Contract
//!
//! - `Fn(<Expression>, <Context>) -> bool`: evaluates a parsed expression
//!   against a JSON context snapshot; missing keys behave as `undefined`.
//! - `EvaluateClause::Fn(<Clause>, <Context>) -> bool`: an absent clause is
//!   `true`; an unparseable clause is `false`.
//! - `ValueToComparableString::Fn(<Value>) -> String` and
//!   `IsTruthy::Fn(<Option<&Value>>) -> bool`: comparison and truthiness
//!   helpers.
//! - `CompiledRegex::Fn(<Pattern>, <CaseInsensitive>) -> Option<Regex>`:
//!   process-wide compiled-regex cache.
//!
//! ## Limits
//!
//! - The compiled-regex cache is unbounded and process-wide; compile failures
//!   are not cached.

use serde_json::Value;

use super::Contract::CompareOperator::Enum as CompareOperator;
use super::Contract::WhenExpression::Enum as WhenExpression;

/// Evaluate a parsed expression against a context-key snapshot
/// (a JSON object mapping key → value). Missing keys are `undefined`.
pub(crate) fn Fn(Expression:&WhenExpression, Context:&Value) -> bool {
	let Lookup = |Key:&str| -> Option<&Value> { Context.get(Key) };

	match Expression {
		WhenExpression::True => true,

		WhenExpression::False => false,

		WhenExpression::Defined(Key) => IsTruthy::Fn(Lookup(Key)),

		WhenExpression::Not(Inner) => !self::Fn(Inner, Context),

		WhenExpression::And(Parts) => {
			Parts.iter().all(|Part| self::Fn(Part, Context))
		},

		WhenExpression::Or(Parts) => {
			Parts.iter().any(|Part| self::Fn(Part, Context))
		},

		WhenExpression::Equals(Key, Literal) => {
			match Lookup(Key) {
				None => {
					Literal == "undefined"
						|| Literal == "false"
						|| Literal.is_empty()
				},

				Some(ContextValue) => {
					ValueToComparableString::Fn(ContextValue) == *Literal
				},
			}
		},

		WhenExpression::NotEquals(Key, Literal) => {
			match Lookup(Key) {
				None => {
					!(Literal == "undefined"
						|| Literal == "false"
						|| Literal.is_empty())
				},

				Some(ContextValue) => {
					ValueToComparableString::Fn(ContextValue) != *Literal
				},
			}
		},

		WhenExpression::Matches(Key, Pattern, CaseInsensitive) => {
			let ContextValue = M!(Let_Some(Lookup(Key), ContextValue, {
				return false;
			}));

			let Subject = ValueToComparableString::Fn(ContextValue);

			match CompiledRegex::Fn(Pattern, *CaseInsensitive) {
				Some(Expression) => Expression.is_match(&Subject),

				None => false,
			}
		},

		WhenExpression::Compare(Key, Operator, Operand) => {
			let Number = match Lookup(Key) {
				Some(Value::Number(N)) => N.as_f64(),

				Some(Value::String(Text)) => Text.parse::<f64>().ok(),

				_ => None,
			};

			let Left = M!(Let_Some(Number, Left, {
				return false;
			}));

			match Operator {
				CompareOperator::Less => Left < *Operand,

				CompareOperator::LessOrEqual => Left <= *Operand,

				CompareOperator::Greater => Left > *Operand,

				CompareOperator::GreaterOrEqual => Left >= *Operand,
			}
		},

		WhenExpression::In(Key, ListKey, Negated) => {
			let Needle = Lookup(Key)
				.map(ValueToComparableString::Fn)
				.unwrap_or_else(|| Key.clone());

			let Contained = match Lookup(ListKey) {
				Some(Value::Array(Items)) => {
					Items
						.iter()
						.any(|Item| ValueToComparableString::Fn(Item) == Needle)
				},

				Some(Value::Object(Map)) => Map.contains_key(&Needle),

				Some(Value::String(Text)) => Text.contains(&Needle),

				_ => false,
			};

			if *Negated { !Contained } else { Contained }
		},
	}
}

/// Comparison string coercion helper.
#[path = "Evaluate/ValueToComparableString.rs"]
pub mod ValueToComparableString;

/// JavaScript truthiness helper.
#[path = "Evaluate/IsTruthy.rs"]
pub mod IsTruthy;

/// Compiled regex cache.
#[path = "Evaluate/CompiledRegex.rs"]
pub mod CompiledRegex;

/// Clause evaluation helper.
#[path = "Evaluate/EvaluateClause.rs"]
pub mod EvaluateClause;
