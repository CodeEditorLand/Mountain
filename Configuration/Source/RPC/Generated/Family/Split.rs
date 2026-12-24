//! # LibraryMountain::RPC::Generated::Family::Split: split a family surface

/// Splits `ExtHostRPC/<Shape>/$<method>` into `(<Shape>, "$<method>")`.
pub fn Fn(Surface:&str) -> Option<(&str, &str)> {
	let Rest = Surface.strip_prefix(super::PREFIX::Const)?;

	let (Shape, Method) = Rest.split_once('/')?;

	if Shape.is_empty() || !Method.starts_with('$') || Method.len() <= 1 {
		return None;
	}

	Some((Shape, Method))
}
