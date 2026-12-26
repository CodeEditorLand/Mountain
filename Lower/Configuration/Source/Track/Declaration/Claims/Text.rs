//! # Track::Declaration::Claims::Text: the string literal one tuple element is.

/// The string literal one tuple element is.
pub(crate) fn Fn(Element:Option<&syn::Expr>) -> Result<String, String> {

	let Some(syn::Expr::Lit(Each)) = Element else {
		return Err("a claim field is not a string".to_string());
	};

	match &Each.lit {
		syn::Lit::Str(Value) => Ok(Value.value()),

		_ => Err("a claim field is not a string".to_string()),
	}
}
