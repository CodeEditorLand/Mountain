//! # LibraryMountain::Test::TileSet::Layer::First_Reports_Layer_Precedence: First_Reports_Layer_Precedence

use LibraryMountain::{
	Generated,
	Tile,
	TileSet::{
		self,
		First,
		Layer,
		Manual,
		Query::Find,
		RPC,
		Trait::Trait as TileSet_Trait,
	},
};

#[test]
fn Fn() {
	let Manual_Surface = Tile::Registry::Tiles::Const[0];

	assert_eq!(First::Fn(Manual_Surface), Some(Layer::Enum::Manual));

	let RPC_Row = Generated::RPC::HANDLERS
		.iter()
		.find(|Row| !Tile::Registry::Known::Fn(Row.Surface))
		.expect("rpc-only surface");

	assert_eq!(First::Fn(RPC_Row.Surface), Some(Layer::Enum::RPC));

	#[cfg(feature = "Water_Override")]
	{
		use LibraryMountain::Override;

		let Override_Row = Override::Surfaces::SURFACES
			.iter()
			.find(|Row| {
				!Tile::Registry::Known::Fn(Row.Surface)
					&& !Row
						.Surface
						.starts_with(LibraryMountain::RPC::Family::PREFIX::Const)
			})
			.expect("override-only surface");

		assert_eq!(First::Fn(Override_Row.Surface), Some(Layer::Enum::Override));
	}

	let Generated_Row = Generated::Index::Surfaces::SURFACES
		.iter()
		.find(|Row| {
			if Tile::Registry::Known::Fn(Row.Surface)
				|| Row.Surface.starts_with(LibraryMountain::RPC::Family::PREFIX::Const)
			{
				return false;
			}

			#[cfg(feature = "Water_Override")]
			if LibraryMountain::Override::Surfaces::SURFACES
				.iter()
				.any(|Override_Row| Override_Row.Surface == Row.Surface)
			{
				return false;
			}

			true
		})
		.expect("generated-only surface");

	assert_eq!(First::Fn(Generated_Row.Surface), Some(Layer::Enum::Generated));

	assert_eq!(First::Fn("VSCodeAPI/unknown/x"), None);
}
