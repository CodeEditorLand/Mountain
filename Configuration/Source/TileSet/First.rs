//! # LibraryMountain::TileSet::First: first serving layer

/// Returns the first layer that serves `Surface`, in precedence order
/// manual -> RPC family -> Override -> Generated, or `None`.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface:&str) -> Option<crate::TileSet::Layer::TileSetLayerEnum> {

	if Contains::Fn::<crate::TileSet::Manual::TileSetManual>(Surface) {
		return Some(Layer::Manual);
	}

	if Contains::Fn::<crate::TileSet::RPC::TileSetRPC>(Surface)

		|| Surface.starts_with(crate::RPC::Generated::Family::PREFIX::Const)

	{
		return Some(Layer::RPC);
	}

	#[cfg(feature = "Surface_Override")]
	if Contains::Fn::<crate::TileSet::Override::TileSetOverride>(Surface) {
		return Some(Layer::Override);
	}

	if Contains::Fn::<crate::TileSet::Generated::TileSetGenerated>(Surface) {
		return Some(Layer::Generated);
	}

	use crate::TileSet::{Layer::TileSetLayerEnum as Layer, Query::Contains};

	None
}
