//! # LibraryMountain::Test::TileSet::Layer::First_Reports_Layer_Precedence: First_Reports_Layer_Precedence

#[test]
fn Fn() {

	assert_eq!(
		First::Fn(Tile::Registry::Tiles::Const[0]),

		Some(Layer::Enum::Manual)
	);

	assert_eq!(
		First::Fn(
			Generated::RPC::HANDLERS
				.iter()
				.find(|Row| !Tile::Registry::Known::Fn(Row.Surface))
				.expect("rpc-only surface")
				.Surface
		),

		Some(Layer::Enum::RPC)
	);

	#[cfg(feature = "Water_Override")]
	{
		assert_eq!(
			First::Fn(
				Override::Surfaces::SURFACES
					.iter()
					.find(|Row| {
						!Tile::Registry::Known::Fn(Row.Surface)

							&& !Row.Surface.starts_with(
								LibraryMountain::RPC::Family::PREFIX::Const,
							)
					})
					.expect("override-only surface")
					.Surface
			),

			Some(Layer::Enum::Override)
		);

		use LibraryMountain::Override;
	}

	assert_eq!(
		First::Fn(
			Generated::Index::Surfaces::SURFACES
				.iter()
				.find(|Row| {
					if Tile::Registry::Known::Fn(Row.Surface)

						|| Row.Surface.starts_with(
							LibraryMountain::RPC::Family::PREFIX::Const,
						) {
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
				.expect("generated-only surface")
				.Surface
		),

		Some(Layer::Enum::Generated)
	);

	assert_eq!(First::Fn("VSCodeAPI/unknown/x"), None);
}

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
