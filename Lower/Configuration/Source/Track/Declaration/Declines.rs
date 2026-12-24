//! # Track::Declaration::Declines: whether a module may hand a method on

//!
//! ## Contract
//!
//! - `Fn(Source) -> bool`: whether the Declining leaf declares `Const` as the
//!   boolean literal `true`; the pipeline reads this as the domain's
//!   `DECLINING` declaration.
//! - `MUST` answer `false` for an absent declaration (mechanism: the final
//!   `false`), and for a value that is not a boolean literal (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not check the const's type or visibility; the first `Const` const
//!   found decides.

/// Whether the module declares that it may decline a claimed method.
pub fn Fn(Source:&syn::File) -> bool {
	for Each in &Source.items {
		let syn::Item::Const(Value) = Each else {
			continue;
		};

		match Value.ident == "Const" {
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
