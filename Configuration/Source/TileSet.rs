//! # LibraryMountain::TileSet: the Water surface layers as generic row sets
//!
//! ## Contract
//!
//! - `TileSet`: a layer of surface rows with `type Row`, `rows() -> &'static
//!   [Self::Row]`, `surface(Row) -> &'static str` and a default `find(Surface)
//!   -> Option<&'static Self::Row>` linear scan.
//! - `Manual`, `RPC`, `Override` and `Generated`: marker types implementing
//!   `TileSet` for the manual `Tile::TILES` layer, the generated
//!   `Generated::RPC::HANDLERS` rows, the authored
//!   `Override::Surfaces::SURFACES` rows and the generated
//!   `Generated::Index::Surfaces::SURFACES` rows.
//! - `Contains::<Set>(Surface)`, `Find::<Set>(Surface)` and
//!   `Each::<Set>(Visit)`: generic membership, lookup and iteration over any
//!   `TileSet`.
//! - `Layer` / `First(Surface)` (`Water_Generated`): the first layer that
//!   serves `Surface` in precedence order manual -> RPC family -> Override ->
//!   Generated; `None` when no layer serves it.
//! - `MUST` keep every layer's rows in its owning table (`Tile::TILES`,
//!   `Generated::RPC::HANDLERS`, `Override::Surfaces::SURFACES`,
//!   `Generated::Index::Surfaces::SURFACES`), never a copied list.
//! - Refuses an unknown surface by returning `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `find` is a linear scan; the generated tables are sorted, the manual table
//!   is sorted, but no binary search is attempted.
//! - `First` classifies ownership only: it does not dispatch. The RPC family
//!   also serves `ExtHostRPC/<Shape>/$<method>` method surfaces that have no
//!   handler row, so the prefix rule stays alongside the RPC rows.
//! - `RPC`, `Override` and `Generated` exist only under `Water_Generated` /
//!   `Water_Override`; `Manual` exists in both feature sets (its rows are empty
//!   without `Water_Generated` because `Tile::TILES` is generated-gated).
//! - No caching: each call rescans the layer.

/// A layer of surface rows addressed by surface id.
pub trait TileSet {
	/// One row in the layer.
	type Row: 'static;

	/// Every row in the layer, in declared order.
	fn rows() -> &'static [Self::Row];

	/// The surface id a row is addressed by.
	fn surface(Row:&Self::Row) -> &'static str;

	/// The first row whose surface id equals `Surface`.
	fn find(Surface:&str) -> Option<&'static Self::Row> {
		for Row in Self::rows() {
			if Self::surface(Row) == Surface {
				return Some(Row);
			}
		}

		None
	}
}

/// The manual `Tile::TILES` layer.
pub struct Manual;

impl TileSet for Manual {
	type Row = &'static str;

	fn rows() -> &'static [Self::Row] {
		#[cfg(feature = "Water_Generated")]
		{
			&crate::Tile::TILES
		}

		#[cfg(not(feature = "Water_Generated"))]
		{
			&[]
		}
	}

	fn surface(Row:&Self::Row) -> &'static str { *Row }
}

/// The generated `Generated::RPC::HANDLERS` layer.
#[cfg(feature = "Water_Generated")]
pub struct RPC;

#[cfg(feature = "Water_Generated")]
impl TileSet for RPC {
	type Row = crate::Generated::RPC::Handler;

	fn rows() -> &'static [Self::Row] { crate::Generated::RPC::HANDLERS }

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}

/// The authored `Override::Surfaces::SURFACES` layer.
#[cfg(feature = "Water_Override")]
pub struct Override;

#[cfg(feature = "Water_Override")]
impl TileSet for Override {
	type Row = crate::Override::Surfaces::Row;

	fn rows() -> &'static [Self::Row] { crate::Override::Surfaces::SURFACES }

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}

/// The generated `Generated::Index::Surfaces::SURFACES` layer.
#[cfg(feature = "Water_Generated")]
pub struct Generated;

#[cfg(feature = "Water_Generated")]
impl TileSet for Generated {
	type Row = crate::Generated::Index::Surfaces::Row;

	fn rows() -> &'static [Self::Row] {
		crate::Generated::Index::Surfaces::SURFACES
	}

	fn surface(Row:&Self::Row) -> &'static str { Row.Surface }
}

/// Whether `Set` has a row for `Surface`.
pub fn Contains<Set:TileSet>(Surface:&str) -> bool {
	Set::find(Surface).is_some()
}

/// The row of `Set` serving `Surface`, or `None`.
pub fn Find<Set:TileSet>(Surface:&str) -> Option<&'static Set::Row> {
	Set::find(Surface)
}

/// Visits every row of `Set` in declared order.
pub fn Each<Set:TileSet>(mut Visit:impl FnMut(&'static Set::Row)) {
	for Row in Set::rows() {
		Visit(Row);
	}
}

/// One surface layer, in dispatch precedence order.
#[cfg(feature = "Water_Generated")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
	/// Manual `Source` tiles (`Tile::TILES`).
	Manual,

	/// Generated `ExtHostRPC` handler rows and the `ExtHostRPC/` prefix family.
	RPC,

	/// Authored override rows (`Override::Surfaces::SURFACES`).
	Override,

	/// Water-generated surface rows (`Generated::Index::Surfaces::SURFACES`).
	Generated,
}

/// Returns the first layer that serves `Surface`, in precedence order
/// manual -> RPC family -> Override -> Generated, or `None`.
#[cfg(feature = "Water_Generated")]
pub fn First(Surface:&str) -> Option<Layer> {
	if Contains::<Manual>(Surface) {
		return Some(Layer::Manual);
	}

	if Contains::<RPC>(Surface)
		|| Surface.starts_with(crate::RPC::Family::PREFIX)
	{
		return Some(Layer::RPC);
	}

	#[cfg(feature = "Water_Override")]
	if Contains::<Override>(Surface) {
		return Some(Layer::Override);
	}

	if Contains::<Generated>(Surface) {
		return Some(Layer::Generated);
	}

	None
}
