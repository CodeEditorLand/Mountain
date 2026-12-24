//! # LibraryMountain::TileSet::First: first serving layer

/// Returns the first layer that serves `Surface`, in precedence order
/// manual -> RPC family -> Override -> Generated, or `None`.
#[cfg(feature = "Water_Generated")]
pub fn Fn(Surface:&str) -> Option<crate::TileSet::Layer::Enum> {
	use crate::TileSet::Layer::Enum as Layer;
	use crate::TileSet::Query::Contains;

	if Contains::Fn::<crate::TileSet::Manual::Struct>(Surface) {
		return Some(Layer::Manual);
	}

	if Contains::Fn::<crate::TileSet::RPC::Struct>(Surface)
		|| Surface.starts_with(crate::RPC::Generated::Family::PREFIX::Const)
	{
		return Some(Layer::RPC);
	}

	#[cfg(feature = "Water_Override")]
	if Contains::Fn::<crate::TileSet::Override::Struct>(Surface) {
		return Some(Layer::Override);
	}

	if Contains::Fn::<crate::TileSet::Generated::Struct>(Surface) {
		return Some(Layer::Generated);
	}

	None
}
