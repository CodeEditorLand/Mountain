//! # LibraryMountain::Tile::Layer::Handle: manual/RPC layer dispatch

/// Dispatches `Surface` to its manual tile or the generic RPC family, or
/// `None` when neither serves it.
///
/// The layers are composed through `TileSet::First`: the manual
/// `Tile::Registry::Tiles::Const` layer first, then the `ExtHostRPC/` RPC
/// family (rows in `Generated::RPC` plus the prefix rule). Compiles in both
/// feature sets: the manual tiles' pure decision functions are unconditional;
/// the RPC family branch exists under `Surface_Generated`.
pub fn Fn(Surface: &str, Args: &str) -> Option<Result<String, String>> {
	#[cfg(feature = "Surface_Generated")]
	match crate::TileSet::First::Fn(Surface) {
		Some(crate::TileSet::Layer::TileSetLayerEnum::Manual) => {
			return super::Manual_Handle::Fn(Surface, Args);
		},

		Some(crate::TileSet::Layer::TileSetLayerEnum::RPC) => {
			return Some(crate::RPC::Generated::Family::Handle::Fn(
				Surface, Args,
			));
		},

		_ => {},
	}

	#[cfg(not(feature = "Surface_Generated"))]
	if let Some(Result) = super::Manual_Handle::Fn(Surface, Args) {
		return Some(Result);
	}

	None
}
