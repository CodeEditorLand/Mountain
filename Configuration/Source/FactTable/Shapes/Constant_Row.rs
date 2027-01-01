//! # LibraryMountain::FactTable::Shapes::Constant_Row: name/value adapter row

/// One name/value row of a const-only generated Rest table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapesConstant_Row {
	/// Generated constant name.
	pub Name: &'static str,

	/// Generated constant value.
	pub Value: &'static str,
}
