//! # Protocol::Delegation::Service::Body::Written: one node as written.

/// One node as written, without the spaces a token stream inserts.
pub(crate) fn Fn<T: quote::ToTokens>(Value: &T) -> String {
	Value
		.to_token_stream()
		.to_string()
		.replace(" :: ", "::")
		.replace(" , ", ", ")
		.replace(" (", "(")
		.replace(" )", ")")
		.replace(" . ", ".")
}

use quote::ToTokens;
