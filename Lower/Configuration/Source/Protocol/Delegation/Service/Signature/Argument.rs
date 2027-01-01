//! # Protocol::Delegation::Service::Signature::Argument: the type one generic wrapper carries.

/// The type one generic wrapper carries.
pub(crate) fn Fn(Type: &syn::Type) -> Option<&syn::Type> {
	let syn::Type::Path(Path) = Type else {
		return None;
	};

	let Segment = Path.path.segments.last()?;

	let syn::PathArguments::AngleBracketed(Args) = &Segment.arguments else {
		return None;
	};

	let syn::GenericArgument::Type(Type) = Args.args.first()? else {
		return None;
	};

	Some(Type)
}
