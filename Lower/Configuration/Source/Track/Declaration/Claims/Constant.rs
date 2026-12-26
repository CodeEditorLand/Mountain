//! # Track::Declaration::Claims::Constant: the expression the `Rows` const declares.

/// The expression the `Rows` const declares.
pub(crate) fn Fn(Source:&syn::File) -> Result<&syn::Expr, String> {

	for Each in &Source.items {
		let syn::Item::Const(Value) = Each else {
			continue;
		};

		match Value.ident == "Rows" {
			true => return Ok(Value.expr.as_ref()),

			false => {},
		}
	}

	Err("no `Rows` claim table".to_string())
}
