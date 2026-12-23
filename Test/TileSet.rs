//! # LibraryMountain::Test::TileSet: generic Water layer tests
//!
//! ## Contract
//!
//! - `Manual_Layer_Mirrors_Tile_Table`: asserts `TileSet::Manual` rows mirror
//!   `Tile::TILES` (same length and values), every manual surface is found and
//!   an unknown surface is `None`.
//! - `Generated_And_RPC_Layers_Mirror_Their_Tables`: asserts the `Generated`
//!   and `RPC` layers mirror `Generated::Index::Surfaces::SURFACES` and
//!   `Generated::RPC::HANDLERS`, and `Find` returns the matching row.
//! - `Override_Layer_Mirrors_Its_Table` (`Water_Override`): asserts the
//!   `Override` layer mirrors `Override::Surfaces::SURFACES`.
//! - `First_Reports_Layer_Precedence`: asserts `TileSet::First` reports manual
//!   -> RPC family -> Override -> Generated for a representative surface of
//!   each layer and `None` for an unknown surface.
//!
//! ## Limits
//!
//! - Static/type-level only: no dispatch, no runtime environment.
//! - Requires `Water_Generated`; compiled out of the default feature set.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use LibraryMountain::{
	Generated,
	Tile,
	TileSet::{
		self,
		Find,
		First,
		Layer,
		Manual,
		RPC,
		TileSet as TileSet_Trait,
	},
};

#[test]
fn Manual_Layer_Mirrors_Tile_Table() {
	assert_eq!(Manual::rows().len(), Tile::TILES.len());

	for (Layer_Row, Tile_Surface) in
		Manual::rows().iter().zip(Tile::TILES.iter())
	{
		assert_eq!(*Layer_Row, *Tile_Surface);
	}

	for Surface in Tile::TILES {
		let Row = Manual::find(Surface).expect("manual row");

		assert_eq!(Manual::surface(Row), Surface);

		assert!(TileSet::Contains::<Manual>(Surface));
	}

	assert!(Manual::find("VSCodeAPI/unknown/x").is_none());
}

#[test]
fn Generated_And_RPC_Layers_Mirror_Their_Tables() {
	assert_eq!(
		TileSet::Generated::rows().len(),
		Generated::Index::Surfaces::SURFACES.len()
	);

	for Row in Generated::Index::Surfaces::SURFACES {
		let Found =
			Find::<TileSet::Generated>(Row.Surface).expect("generated row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Tile, Row.Tile);

		assert_eq!(Found.Provider, Row.Provider);
	}

	assert_eq!(RPC::rows().len(), Generated::RPC::HANDLERS.len());

	for Row in Generated::RPC::HANDLERS {
		let Found = Find::<RPC>(Row.Surface).expect("rpc row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Shape, Row.Shape);

		assert_eq!(Found.Provider, Row.Provider);
	}

	assert!(Find::<RPC>("ExtHostRPC/NotAShape").is_none());
}

#[cfg(feature = "Water_Override")]
#[test]
fn Override_Layer_Mirrors_Its_Table() {
	use LibraryMountain::Override;

	assert_eq!(
		TileSet::Override::rows().len(),
		Override::Surfaces::SURFACES.len()
	);

	for Row in Override::Surfaces::SURFACES {
		let Found =
			Find::<TileSet::Override>(Row.Surface).expect("override row");

		assert_eq!(Found.Surface, Row.Surface);

		assert_eq!(Found.Provider, Row.Provider);
	}
}

#[test]
fn First_Reports_Layer_Precedence() {
	let Manual_Surface = Tile::TILES[0];

	assert_eq!(First(Manual_Surface), Some(Layer::Manual));

	let RPC_Row = Generated::RPC::HANDLERS
		.iter()
		.find(|Row| !Tile::Known(Row.Surface))
		.expect("rpc-only surface");

	assert_eq!(First(RPC_Row.Surface), Some(Layer::RPC));

	#[cfg(feature = "Water_Override")]
	{
		use LibraryMountain::Override;

		let Override_Row = Override::Surfaces::SURFACES
			.iter()
			.find(|Row| {
				!Tile::Known(Row.Surface)
					&& !Row
						.Surface
						.starts_with(LibraryMountain::RPC::Family::PREFIX)
			})
			.expect("override-only surface");

		assert_eq!(First(Override_Row.Surface), Some(Layer::Override));
	}

	let Generated_Row = Generated::Index::Surfaces::SURFACES
		.iter()
		.find(|Row| {
			if Tile::Known(Row.Surface)
				|| Row.Surface.starts_with(LibraryMountain::RPC::Family::PREFIX)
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

	assert_eq!(First(Generated_Row.Surface), Some(Layer::Generated));

	assert_eq!(First("VSCodeAPI/unknown/x"), None);
}
