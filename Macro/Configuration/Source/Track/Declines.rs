//! # Track::Declines: whether a module may hand a method on
//!
//! ## What this is
//!
//! Whether the module declares `pub const DECLINING: bool = true`.
//!
//! ## Why it exists
//!
//! `Try!` treats `None` as a failure - "you claimed it, so you must answer" -
//! and `TryDeclining!` treats it as "not mine". A domain that intercepts
//! selectively needs the second convention, and the convention has to be stated
//! where the domain lives, not only where it is dispatched, so that a reader of
//! the module knows which contract its `None` follows.
//!
//! ## What it refuses
//!
//! - A default yes: an absent declaration is `false`, so silence means "must
//!   answer".
//! - A non-literal value: only a boolean literal is a declaration.

/// Whether the module declares that it may decline a claimed method.
pub fn Fn(Source:&syn::File) -> bool {
	for Each in &Source.items {
		let syn::Item::Const(Value) = Each else {
			continue;
		};

		match Value.ident == "DECLINING" {
			true => {
				return match &*Value.expr {
					syn::Expr::Lit(Each) => {
						match &Each.lit {
							syn::Lit::Bool(Bool) => Bool.value,

							_ => false,
						}
					},

					_ => false,
				};
			},

			false => {},
		}
	}

	false
}
