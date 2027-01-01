//! # LibraryMountain::Test::TileSet::Layer::Manual_Layer_Mirrors_Tile_Table: manual layer lookup contract
//!
//! ## Contract
//!
//! - Every surface in the generated tile registry MUST be found by the manual
//!   layer and report the same surface identity.
//! - `TileSet::Query::Contains::Fn` MUST accept every generated tile surface in
//!   the manual layer.
//! - An unknown surface MUST be refused as `None` (absence law).
//!
//! ## Limits
//!
//! - Lookup behavior only; row-array mirror equality is a generated-owner
//!   invariant and is not re-asserted as a literal snapshot.

#[test]
fn Fn() {

	for Surface in Tile::Registry::Tiles::Const {
		assert_eq!(
			Manual::TileSetManual::surface(
				Manual::TileSetManual::find(Surface).expect("manual row")
			),

			Surface
		);

		assert!(TileSet::Query::Contains::Fn::<Manual::TileSetManual>(Surface));
	}

	assert!(Manual::TileSetManual::find("VSCodeAPI/unknown/x").is_none());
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
