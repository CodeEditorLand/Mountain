//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Serialize: canonical when-clause serialization
//!
//! ## Contract
//!
//! - `Fn(<Expression>) -> String`: renders a normalized expression exactly like
//!   VS Code's `ContextKeyExpression.serialize()`:
//!   - `true`/`false`, bare keys, `!key`, `key == 'value'`, `key != 'value'`,
//!     `key =~ /pattern/flags`, `!(key =~ /pattern/flags)`, `key > value` (and
//!     `<`, `<=`, `>=`), `key in 'other'`, `key not in 'other'`;
//!   - `And` joins its terms with ` && `, `Or` joins its terms with ` || `.
//! - `MUST` round-trip through `Parse::Fn` to an equal normalized expression
//!   for expressions produced by `Parse::Fn`/`Negate::Fn`.
//!
//! ## Limits
//!
//! - Regex `source` is the pattern text Land stored; JavaScript's `RegExp` may
//!   canonicalize escapes differently (for example `/` inside a character
//!   class), which this renderer does not re-escape.
//! - Numeric operands use JavaScript number spelling for integral values (`1.0`
//!   -> `1`); non-integral values use Rust's `Display` spelling.

/// Serializes a normalized expression like VS Code's `serialize()`.
pub(crate) fn Fn(Expression:&WhenExpression) -> String {

	match Expression {
		WhenExpression::True => "true".to_string(),

		WhenExpression::False => "false".to_string(),

		WhenExpression::Defined(Key) => Key.clone(),

		WhenExpression::Not(Inner) => {
			match Inner.as_ref() {
				WhenExpression::Matches(..) => {
					format!("!({})", self::Fn(Inner))
				},

				_ => format!("!{}", self::Fn(Inner)),
			}
		},

		WhenExpression::And(Parts) => {
			Parts.iter().map(self::Fn).collect::<Vec<String>>().join(" && ")
		},

		WhenExpression::Or(Parts) => {
			Parts.iter().map(self::Fn).collect::<Vec<String>>().join(" || ")
		},

		WhenExpression::Equals(Key, Value_) => {
			format!("{} == '{}'", Key, Value_)
		},

		WhenExpression::NotEquals(Key, Value_) => {
			format!("{} != '{}'", Key, Value_)
		},

		WhenExpression::Matches(Key, Pattern, Flags) => {
			format!("{} =~ /{}/{}", Key, Pattern, Flags)
		},

		WhenExpression::Compare(Key, Operator, Operand) => {
			format!(
				"{} {} {}",

				Key,

				(match Operator {
					CompareOperator::Less => "<",

					CompareOperator::LessOrEqual => "<=",

					CompareOperator::Greater => ">",

					CompareOperator::GreaterOrEqual => ">=",
				}),

				(match Operand {
					CompareOperand::Number(Number) => {
						if Number.fract() == 0.0 && Number.is_finite() {
							format!("{:.0}", Number)
						} else {
							format!("{}", Number)
						}
					},

					CompareOperand::Text(Text) => Text.clone(),
				})
			)
		},

		WhenExpression::In(Key, ListKey, false) => {
			format!("{} in '{}'", Key, ListKey)
		},

		WhenExpression::In(Key, ListKey, true) => {
			format!("{} not in '{}'", Key, ListKey)
		},
	}
}

use super::Contract::{
	CompareOperand::ContractCompareOperand as CompareOperand,
	CompareOperator::ContractCompareOperator as CompareOperator,
	WhenExpression::ContractWhenExpression as WhenExpression,
};
