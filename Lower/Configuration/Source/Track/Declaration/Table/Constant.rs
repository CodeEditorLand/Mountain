//! # Track::Declaration::Table::Constant: the expression the registration leaf's `Const` declares.

/// The expression the registration leaf's `Const` declares.
pub(crate) fn Fn(Source:&syn::File) -> Result<&syn::Expr, String> {

	for Each in &Source.items {
		let syn::Item::Const(Value) = Each else {
			continue;
		};

		match Value.ident == "Const" {
			true => return Ok(Value.expr.as_ref()),

			false => {},
		}
	}

	Err("no `REGISTRATION` table".to_string())
}
