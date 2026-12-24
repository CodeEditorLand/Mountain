//! # Protocol::Delegation::Service::Signature::Deep: the name of the type one wrapper carries.

/// The name of the type one wrapper carries, or of the wrapper itself.
pub(crate) fn Fn(Type:&syn::Type) -> Option<String> {
	match Argument(Type) {
		Some(Inner) => Some(Text(Inner)),

		None => Name(Type),
	}
}

use super::Argument::Fn as Argument;
use super::Name::Fn as Name;
use super::Text::Fn as Text;
