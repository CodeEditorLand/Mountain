//! # Track::Predicate::Forms::Syntax::MatchForms: the predicate forms one match states.

/// The predicate forms one `match` states.
pub(crate) fn Fn(
	Whole:&syn::Expr,

	Each:&syn::ExprMatch,

	Table:&Table,
) -> Predicate {
	let mut Forms:Vec<Predicate> = Vec::new();

	for Arm in &Each.arms {
		match matches!(&Arm.pat, syn::Pat::Guard(_)) {
			true => return Predicate::Unsupported(Render(Whole)),

			false => {},
		}

		match &Arm.pat {
			// A wildcard is the fallback, and its answer decides whether the
			// literals above it are the whole claim. `_ => true` makes the
			// predicate accept every method, so recording only the literals
			// would understate it.
			syn::Pat::Wild(_) => {
				match Body(&Arm.body) {
					Some(false) => continue,

					_ => return Predicate::Unsupported(Render(Whole)),
				}
			},

			_ => {},
		}

		match Body(&Arm.body) {
			Some(true) => {
				for Text in Patterns::Fn(&Arm.pat) {
					Forms.push(Predicate::Exact(Text));
				}
			},

			Some(false) => return Predicate::Unsupported(Render(Whole)),

			None => return Predicate::Unsupported(Render(Whole)),
		}
	}

	match Forms.is_empty() {
		true => Predicate::Unsupported(Render(Whole)),

		false => Predicate::Any(Forms),
	}
}

use crate::Track::Declaration::Claims::Table::Type as Table;
use crate::Track::Syntax::Patterns;
use super::super::super::Enum::Type as Predicate;
use super::Body::Fn as Body;
use super::Render::Fn as Render;
