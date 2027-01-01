//! # LibraryMountain::Test::TileSet::Layer::First_Reports_Layer_Precedence: First_Reports_Layer_Precedence

#[test]
fn Fn() {

	assert_eq!(
		First::Fn(Tile::Registry::Tiles::Const[0]),

		Some(Layer::TileSetLayerEnum::Manual)
	);

	assert_eq!(
		First::Fn(
			Generated::RPC::HANDLERS
				.iter()
				.find(|Row| !Tile::Registry::Known::Fn(Row.Surface))
				.expect("rpc-only surface")
				.Surface
		),

		Some(Layer::TileSetLayerEnum::RPC)
	);

	#[cfg(feature = "Surface_Override")]
	{
		assert_eq!(
			First::Fn(
				Surface::Projection::Surfaces::Override_Rows()
					.iter()
					.find(|Row| {
						!Tile::Registry::Known::Fn(Row.Body.Member.as_str())

							&& !Row.Body.Member.starts_with(
								LibraryMountain::RPC::Family::PREFIX::Const,
							)
					})
					.expect("override-only surface")
					.Body
					.Member
					.as_str()
			),

			Some(Layer::TileSetLayerEnum::Override)
		);

		use LibraryMountain::Override;
	}

	assert_eq!(
		First::Fn(
			Surface::Projection::Surfaces::Rows()
				.iter()
				.find(|Row| {
					if Tile::Registry::Known::Fn(Row.Body.Member.as_str())

						|| Row.Body.Member.starts_with(
							LibraryMountain::RPC::Family::PREFIX::Const,
						) {
						return false;
					}

					#[cfg(feature = "Surface_Override")]
					if LibraryMountain::Surface::Projection::Surfaces::Override_Rows()
						.iter()
						.any(|Override_Row| {
							Override_Row.Body.Member == Row.Body.Member
						})

					{
						return false;
					}

					true
				})
				.expect("generated-only surface")
				.Body
				.Member
				.as_str()
		),

		Some(Layer::TileSetLayerEnum::Generated)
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
		Trait::MountainTileSet as TileSet_Trait,
	},
};
