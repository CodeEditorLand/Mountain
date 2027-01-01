//! # Protocol::Delegation::Service::Signature::Name: the last segment of one path type.

/// The last segment of one path type.
pub(crate) fn Fn(Type: &syn::Type) -> Option<String> {
	let syn::Type::Path(Path) = Type else {
		return None;
	};

	Some(Path.path.segments.last()?.ident.to_string())
}
