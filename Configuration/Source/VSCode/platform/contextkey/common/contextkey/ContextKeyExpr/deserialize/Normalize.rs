//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Normalize: normalize an expression like VS Code's ContextKeyExpr factories
//!
//! ## Contract
//!
//! - `Fn(<Expression>) -> Expression`: recursively normalizes a parsed
//!   expression exactly like the constructors called by VS Code's parser
//!   (`ContextKeyExpr.and/or/has/not`, `ContextKeyAndExpr._normalizeArr`,
//!   `ContextKeyOrExpr._normalizeArr`, `uri.ts`-independent):
//!   - `Not(inner)` becomes the negation of the normalized `inner`
//!     (`Negate::Fn`), so `!true` -> `false`, `!false` -> `true`, `!(a && b)`
//!     -> `!a || !b`, `!!a` -> `a`;
//!   - `And` drops `true`, returns `false` on `false`, flattens nested `And`,
//!     sorts by `Compare::Cmp`, removes duplicates, distributes any `Or` term
//!     over the remaining terms, flattens an `Or` that collapsed to a single
//!     `And`, and (when `ExtraRedundantCheck` is on) folds `A && !A` to
//!     `false`;
//!   - `Or` drops `false`, returns `true` on `true`, flattens nested `Or`,
//!     sorts, removes duplicates, and (when `ExtraRedundantCheck` is on) folds
//!     `A || !A` to `true`.
//! - `NormalizeAnd(<Parts>, ExtraRedundantCheck)` / `NormalizeOr(<Parts>,
//!   ExtraRedundantCheck)`: the array normalizers used by `Fn`, `Negate` and
//!   the parser.
//! - `MUST` return a tree with `Or` never nested inside `And`, `And`/`Or`
//!   sorted and duplicate-free, constants folded, and `Not` only wrapping
//!   `Defined` or `Matches`.
//!
//! ## Limits
//!
//! - An empty `And`/`Or` array (which the parser never produces) normalizes to
//!   `true`/`false` instead of VS Code's `undefined`.

/// Recursively normalizes an expression.
pub(crate) fn Fn(Expression:WhenExpression) -> WhenExpression {

	match Expression {
		WhenExpression::True
		| WhenExpression::False
		| WhenExpression::Defined(_)

		| WhenExpression::Equals(..)

		| WhenExpression::NotEquals(..)

		| WhenExpression::Matches(..)

		| WhenExpression::Compare(..)

		| WhenExpression::In(..) => Expression,

		WhenExpression::Not(Inner) => {
			let Normalized = Fn(Inner.as_ref().clone());

			Negate::Fn(&Normalized)
		},

		WhenExpression::And(Parts) => {
			NormalizeAnd(
				{
					let Eliminated:Vec<WhenExpression> =
						Parts.into_iter().map(Fn).collect();

					Eliminated
				},

				true,
			)
		},

		WhenExpression::Or(Parts) => {
			NormalizeOr(
				{
					let Eliminated:Vec<WhenExpression> =
						Parts.into_iter().map(Fn).collect();

					Eliminated
				},

				true,
			)
		},
	}
}

/// `ContextKeyAndExpr._normalizeArr`: normalize the terms of a conjunction.
pub(crate) fn NormalizeAnd(
	Arr:Vec<WhenExpression>,

	ExtraRedundantCheck:bool,
) -> WhenExpression {

	let mut Expr:Vec<WhenExpression> = Vec::new();

	let mut HasTrue = false;

	for Each in Arr {
		match Each {
			WhenExpression::True => {
				HasTrue = true;
			},

			WhenExpression::False => return WhenExpression::False,

			WhenExpression::And(Parts) => Expr.extend(Parts),

			Other => Expr.push(Other),
		}
	}

	if Expr.is_empty() {
		let _ = HasTrue;

		return WhenExpression::True;
	}

	if Expr.len() == 1 {
		if let Some(Only) = Expr.pop() {
			return Only;
		}
	}

	Expr.sort_by(|Left, Right| Compare::Cmp(Left, Right).cmp(&0));

	// Eliminate duplicate terms.
	let mut Expr = Dedup(Expr);

	if Expr.len() == 1 {
		if let Some(Only) = Expr.pop() {
			return Only;
		}
	}

	// Distribute any OR expression: `(a || b) && c` -> `a && c || b && c`.
	while Expr.len() > 1 {
		let OrIndex = match Expr
			.iter()
			.rposition(|Each| matches!(Each, WhenExpression::Or(_)))

		{
			Some(Index) => Index,

			None => break,
		};

		let LastParts = match Expr.remove(OrIndex) {
			WhenExpression::Or(Parts) => Parts,

			Other => {
				Expr.push(Other);

				break;
			},
		};

		let Some(SecondToLast) = Expr.pop() else {
			break;
		};

		let ResultElement = NormalizeOr(
			{
				let Eliminated:Vec<WhenExpression> = LastParts
					.into_iter()
					.map(|Element| {
						NormalizeAnd(
							vec![Element, SecondToLast.clone()],

							ExtraRedundantCheck,
						)
					})
					.collect();

				Eliminated
			},

			Expr.is_empty(),
		);

		if matches!(ResultElement, WhenExpression::False) {
			return WhenExpression::False;
		}

		Expr.push(ResultElement);

		Expr.sort_by(|Left, Right| Compare::Cmp(Left, Right).cmp(&0));
	}

	if Expr.len() == 1 {
		if let Some(Only) = Expr.pop() {
			return Only;
		}
	}

	// A distributed OR that collapsed into a single AND must not stay nested.
	if Expr.iter().any(|Each| matches!(Each, WhenExpression::And(_))) {
		let mut Terms:Vec<WhenExpression> = Vec::new();

		for Each in Expr {
			match Each {
				WhenExpression::And(Parts) => Terms.extend(Parts),

				Other => Terms.push(Other),
			}
		}

		Terms.sort_by(|Left, Right| Compare::Cmp(Left, Right).cmp(&0));

		Expr = Dedup(Terms);
	}

	if ExtraRedundantCheck {
		for Left in 0..Expr.len() {
			for Right in (Left + 1)..Expr.len() {
				if Compare::Equals(&Negate::Fn(&Expr[Left]), &Expr[Right]) {
					return WhenExpression::False;
				}
			}
		}

		if Expr.len() == 1 {
			if let Some(Only) = Expr.pop() {
				return Only;
			}
		}
	}

	WhenExpression::And(Expr)
}

/// `ContextKeyOrExpr._normalizeArr`: normalize the terms of a disjunction.
pub(crate) fn NormalizeOr(
	Arr:Vec<WhenExpression>,

	ExtraRedundantCheck:bool,
) -> WhenExpression {

	let mut Expr:Vec<WhenExpression> = Vec::new();

	let mut HasFalse = false;

	for Each in Arr {
		match Each {
			WhenExpression::False => {
				HasFalse = true;
			},

			WhenExpression::True => return WhenExpression::True,

			WhenExpression::Or(Parts) => Expr.extend(Parts),

			Other => Expr.push(Other),
		}
	}

	if Expr.is_empty() {
		let _ = HasFalse;

		return WhenExpression::False;
	}

	Expr.sort_by(|Left, Right| Compare::Cmp(Left, Right).cmp(&0));

	if Expr.len() == 1 {
		if let Some(Only) = Expr.pop() {
			return Only;
		}
	}

	let mut Expr = Dedup(Expr);

	if Expr.len() == 1 {
		if let Some(Only) = Expr.pop() {
			return Only;
		}
	}

	if ExtraRedundantCheck {
		for Left in 0..Expr.len() {
			for Right in (Left + 1)..Expr.len() {
				if Compare::Equals(&Negate::Fn(&Expr[Left]), &Expr[Right]) {
					return WhenExpression::True;
				}
			}
		}

		if Expr.len() == 1 {
			if let Some(Only) = Expr.pop() {
				return Only;
			}
		}
	}

	WhenExpression::Or(Expr)
}

/// Removes adjacent duplicate terms from a sorted list.
fn Dedup(Expr:Vec<WhenExpression>) -> Vec<WhenExpression> {

	let mut Deduped:Vec<WhenExpression> = Vec::with_capacity(Expr.len());

	for Each in Expr {
		let Duplicate = Deduped
			.last()
			.map_or(false, |Previous| Compare::Equals(Previous, &Each));

		if !Duplicate {
			Deduped.push(Each);
		}
	}

	Deduped
}

use super::{
	Compare,
	Contract::WhenExpression::ContractWhenExpression as WhenExpression,
	Negate,
};
