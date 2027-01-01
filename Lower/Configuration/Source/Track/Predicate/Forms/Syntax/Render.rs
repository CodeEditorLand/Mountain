//! # Track::Predicate::Forms::Syntax::Render: the source text of one expression.

/// The source text of one expression, for an unclassified form.
pub(crate) fn Fn(Expression:&syn::Expr) -> String {

	use quote::ToTokens;

	Expression.to_token_stream().to_string()
}
