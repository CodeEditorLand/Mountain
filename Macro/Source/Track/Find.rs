//! # Track::Find: the outer `match MethodName` of a block
//!
//! ## What this is
//!
//! The one `match` statement whose subject is the method-name binding.
//!
//! ## Why it exists
//!
//! A handler body may contain further matches - on a parameter, on a provider
//! kind, on a nested result. Only the outer match is the operation dispatch, and
//! selecting it by subject is what keeps an inner match from being read as a
//! second set of wire methods.
//!
//! ## What it refuses
//!
//! - A text search: the subject is a syntax node, not a substring.
//! - A fallback to the first match: a block with no match on the method name
//!   answers `None`.

/// The outer `match MethodName` of one block.
pub fn Fn<'a>(Statements:&'a [syn::Stmt]) -> Option<&'a syn::ExprMatch> {
	for Each in Statements {
		let syn::Stmt::Expr(syn::Expr::Match(Value), _) = Each else {
			continue;
		};

		match IsMethod(&Value.expr) {
			true => return Some(Value),

			false => {},
		}
	}

	None
}

/// Whether an expression is the method-name binding.
///
/// Implementation detail: `IsMethod` is private and used by `Fn` alone.
fn IsMethod(Expression:&syn::Expr) -> bool {
	match Expression {
		syn::Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident == "MethodName",

				None => false,
			}
		},

		_ => false,
	}
}
