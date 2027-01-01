//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate: evaluate a parsed when clause
//!
//! ## Contract
//!
//! - `Fn(<Expression>, <Context>) -> bool`: evaluates a parsed (normalized)
//!   expression against a JSON context snapshot with VS Code's semantics
//!   (`contextkey.ts`):
//!   - bare keys use JavaScript truthiness; a missing key is `undefined`;
//!   - `==`/`!=` use JavaScript loose equality against the string literal
//!     (numbers/booleans coerce the literal with `Number()`, strings compare
//!     directly, `null`/`undefined` equal no string, arrays/objects compare
//!     their `String()` form);
//!   - `=~` tests `RegExp.test(value)` (`String(value)`, so a missing key tests
//!     `"undefined"` and `null` tests `"null"`) with `i`/`m`/`s` flags;
//!   - `<`/`<=`/`>`/`>=` compare `parseFloat(value)` with the numeric operand
//!     and are always `false` for a non-numeric operand;
//!   - `in`/`not in` test strict membership: arrays use `includes` (strict
//!     equality), objects use own-property lookup on a string item, strings
//!     and other sources are `false`; on Windows `file:///` items compare
//!     case-insensitively.
//! - `EvaluateClause::Fn(<Clause>, <Context>) -> bool`: an absent clause is
//!   `true`; an unparseable clause is `false`.
//! - `ValueToComparableString::Fn(<Value>) -> String` and
//!   `IsTruthy::Fn(<Option<&Value>>) -> bool`: JavaScript `String()` and
//!   truthiness helpers.
//! - `CompiledRegex::Fn(<Pattern>, <Flags>) -> Option<Regex>`: process-wide
//!   compiled-regex cache.
//! - `JsNumber::{ParseFloat, ToNumber, NumberToString}`: JavaScript number
//!   coercion helpers.
//!
//! ## Limits
//!
//! - The compiled-regex cache is unbounded and process-wide; compile failures
//!   are not cached.
//! - Rust `regex` has no backreferences or look-around, so patterns using those
//!   JavaScript features compile to `None` and evaluate `false`; the
//!   `u`/`g`/`y` flags have no Rust-regex equivalent and are dropped.
//! - JSON has no `undefined` or `NaN`; only explicit `null` and numbers are
//!   representable.

/// Evaluate a parsed expression against a context-key snapshot
/// (a JSON object mapping key → value). Missing keys are `undefined`.
pub(crate) fn Fn(Expression: &WhenExpression, Context: &Value) -> bool {
	match Expression {
		WhenExpression::True => true,

		WhenExpression::False => false,

		WhenExpression::Defined(Key) => IsTruthy::Fn(Context.get(Key)),

		WhenExpression::Not(Inner) => !self::Fn(Inner, Context),

		WhenExpression::And(Parts) => {
			Parts.iter().all(|Part| self::Fn(Part, Context))
		},

		WhenExpression::Or(Parts) => {
			Parts.iter().any(|Part| self::Fn(Part, Context))
		},

		WhenExpression::Equals(Key, Literal) => {
			LooseEquals(Context.get(Key), Literal)
		},

		WhenExpression::NotEquals(Key, Literal) => {
			!LooseEquals(Context.get(Key), Literal)
		},

		WhenExpression::Matches(Key, Pattern, Flags) => {
			let Subject = match Context.get(Key) {
				Some(ContextValue) => ValueToComparableString::Fn(ContextValue),

				None => "undefined".to_string(),
			};

			match CompiledRegex::Fn(Pattern, Flags) {
				Some(Expression) => Expression.is_match(&Subject),

				None => false,
			}
		},

		WhenExpression::Compare(Key, Operator, Operand) => {
			let Right = match Operand {
				CompareOperand::Number(Number) => *Number,

				CompareOperand::Text(_) => return false,
			};

			let Left = match ParseFloatValue(Context.get(Key)) {
				Some(Number) => Number,

				None => return false,
			};

			match Operator {
				CompareOperator::Less => Left < Right,

				CompareOperator::LessOrEqual => Left <= Right,

				CompareOperator::Greater => Left > Right,

				CompareOperator::GreaterOrEqual => Left >= Right,
			}
		},

		WhenExpression::In(Key, ListKey, Negated) => {
			let Contained = InList(Context.get(Key), Context.get(ListKey));

			if *Negated { !Contained } else { Contained }
		},
	}
}

/// JavaScript loose equality between a context value and a string literal.
fn LooseEquals(Value_: Option<&Value>, Literal: &str) -> bool {
	match Value_ {
		// `undefined == 'x'` and `null == 'x'` are both false.
		None | Some(Value::Null) => false,

		Some(Value::String(Text)) => Text.as_str() == Literal,

		Some(Value::Number(Number)) => {
			match (Number.as_f64(), JsNumber::ToNumber(Literal)) {
				(Some(Left), Some(Right)) => Left == Right,

				_ => false,
			}
		},

		Some(Value::Bool(Flag)) => {
			match JsNumber::ToNumber(Literal) {
				Some(Right) => (if *Flag { 1.0 } else { 0.0 }) == Right,

				None => false,
			}
		},

		Some(Other) => ValueToComparableString::Fn(Other) == Literal,
	}
}

/// JavaScript `parseFloat(value)` for a context value.
fn ParseFloatValue(Value_: Option<&Value>) -> Option<f64> {
	match Value_ {
		Some(Value::Number(Number)) => Number.as_f64(),

		Some(Value::String(Text)) => JsNumber::ParseFloat(Text),

		Some(Other) => {
			match Other {
				Value::Array(_) | Value::Object(_) => {
					JsNumber::ParseFloat(&ValueToComparableString::Fn(Other))
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// `ContextKeyInExpr.evaluate`: strict membership over arrays/objects.
fn InList(Item: Option<&Value>, Source: Option<&Value>) -> bool {
	match Source {
		Some(Value::Array(Items)) => {
			if let Some(Item) = Item {
				if Items.iter().any(|Each| StrictEquals(Each, Item)) {
					return true;
				}

				#[cfg(windows)]
				{
					if let Value::String(Text) = Item {
						if Text.starts_with("file:///") {
							return Items.iter().any(|Each| {
								match Each {
									Value::String(Candidate) => {
										Candidate.to_lowercase()
											== Text.to_lowercase()
									},

									_ => false,
								}
							});
						}
					}
				}
			}

			false
		},

		Some(Value::Object(Map)) => {
			if let Some(Value::String(Text)) = Item {
				if Map.contains_key(Text.as_str()) {
					return true;
				}

				#[cfg(windows)]
				{
					if Text.starts_with("file:///") {
						return Map.keys().any(|Key| {
							Key.to_lowercase() == Text.to_lowercase()
						});
					}
				}
			}

			false
		},

		// VS Code only handles arrays and non-null objects; a string or
		// missing source is never a match.
		_ => false,
	}
}

/// JavaScript strict equality for JSON values (arrays/objects are never
/// reference-equal across distinct JSON nodes).
fn StrictEquals(Left: &Value, Right: &Value) -> bool {
	match (Left, Right) {
		(Value::Null, Value::Null) => true,

		(Value::Bool(A), Value::Bool(B)) => A == B,

		(Value::String(A), Value::String(B)) => A == B,

		(Value::Number(A), Value::Number(B)) => {
			match (A.as_f64(), B.as_f64()) {
				(Some(A), Some(B)) => A == B,

				_ => false,
			}
		},

		_ => false,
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

/// JavaScript number coercion helpers.
#[path = "Evaluate/JsNumber.rs"]
pub(crate) mod JsNumber;

use serde_json::Value;

use super::Contract::{
	CompareOperand::ContractCompareOperand as CompareOperand,
	CompareOperator::ContractCompareOperator as CompareOperator,
	WhenExpression::ContractWhenExpression as WhenExpression,
};
