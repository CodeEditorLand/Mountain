//! # Protocol::Delegation::Service::Signature::Response: the response type a method is declared with.

use super::Argument::Fn as Argument;
use super::Deep::Fn as Deep;

/// The response type a method is declared with.
///
/// The declared type is `Result<Response<X>, Status>`, so the name wanted is
/// the type `Response` carries.
pub(crate) fn Fn(Signature:&syn::Signature) -> Option<String> {
	let syn::ReturnType::Type(_, Type) = &Signature.output else {
		return None;
	};

	Deep(Argument(Type)?)
}
