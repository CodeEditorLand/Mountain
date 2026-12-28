//! # Protocol::Delegation::Service::Signature::Request: the request type a method is declared with.

/// The request type a method is declared with.
pub(crate) fn Fn(Signature:&syn::Signature) -> Option<String> {

	let syn::FnArg::Typed(Typed) = Signature.inputs.iter().nth(1)? else {
		return None;
	};

	Deep(&Typed.ty)
}

use super::Deep::Fn as Deep;
