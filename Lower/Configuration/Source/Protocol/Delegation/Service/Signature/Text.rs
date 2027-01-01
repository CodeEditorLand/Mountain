//! # Protocol::Delegation::Service::Signature::Text: one type as written.

/// One type as written, without the spaces a token stream inserts.
pub(crate) fn Fn(Type:&syn::Type) -> String {

	Type.to_token_stream().to_string().replace(" :: ", "::")
}

use quote::ToTokens;
