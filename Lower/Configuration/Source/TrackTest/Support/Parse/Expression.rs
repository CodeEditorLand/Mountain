//! # TrackTest::Support::Parse::Expression: one expression, parsed.

/// One expression, parsed.
pub(crate) fn Fn(Text: &str) -> syn::Expr {
	syn::parse_str::<syn::Expr>(Text).expect("the fixture must parse")
}
