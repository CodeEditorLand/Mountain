//! # LibraryMountain::FactTable::Shapes::Lifecycle_Row: lifecycle adapter row

/// One lifecycle phase row of the const-only generated `Lifecycle` table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapesLifecycle_Row {
	/// Generated phase name.
	pub Name: &'static str,

	/// Generated phase number.
	pub Phase: u8,
}
