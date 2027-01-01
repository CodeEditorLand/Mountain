//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Implies: provable implication between when clauses
//!
//! ## Contract
//!
//! - `Fn(P, Q) -> bool`: returns `true` when `P` provably implies `Q`, ported
//!   verbatim from VS Code's `implies(p, q)` (`contextkey.ts:2130-2169`):
//!   `false` implies anything, anything implies `true`; `Or` on the left only
//!   implies an `Or` on the right that includes every left element; `Or` on the
//!   right is implied when any right element is implied; `And` on the left
//!   implies an `And` on the right whose elements are all included, and
//!   otherwise implies `Q` when any left element does; leaves compare by
//!   `Compare::Equals`.
//! - Inputs are expected to be normalized (sorted) expressions as returned by
//!   `Parse::Fn`.
//!
//! ## Limits
//!
//! - Syntactic/provable implication only, exactly like VS Code; it does not
//!   decide arbitrary boolean entailment (for example it does not know that `a
//!   || b` implies `a || c` when `b` implies `c`).

/// Returns true if it is provable that `P` implies `Q`.
pub(crate) fn Fn(P: &WhenExpression, Q: &WhenExpression) -> bool {
	if matches!(P, WhenExpression::False) || matches!(Q, WhenExpression::True) {
		return true;
	}

	if let WhenExpression::Or(Parts) = P {
		if let WhenExpression::Or(Other) = Q {
			return AllElementsIncluded(Parts, Other);
		}

		return false;
	}

	if let WhenExpression::Or(Parts) = Q {
		for Element in Parts {
			if self::Fn(P, Element) {
				return true;
			}
		}

		return false;
	}

	if let WhenExpression::And(Parts) = P {
		if let WhenExpression::And(Other) = Q {
			return AllElementsIncluded(Other, Parts);
		}

		for Element in Parts {
			if self::Fn(Element, Q) {
				return true;
			}
		}

		return false;
	}

	Compare::Equals(P, Q)
}

/// Returns true if every element of the sorted `P` is also present in the
/// sorted `Q`.
fn AllElementsIncluded(P: &[WhenExpression], Q: &[WhenExpression]) -> bool {
	let mut PIndex = 0usize;

	let mut QIndex = 0usize;

	while PIndex < P.len() && QIndex < Q.len() {
		let Order = Compare::Cmp(&P[PIndex], &Q[QIndex]);

		if Order < 0 {
			return false;
		} else if Order == 0 {
			PIndex += 1;

			QIndex += 1;
		} else {
			QIndex += 1;
		}
	}

	PIndex == P.len()
}

use super::{
	Compare,
	Contract::WhenExpression::ContractWhenExpression as WhenExpression,
};
