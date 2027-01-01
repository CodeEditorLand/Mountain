//! # Protocol::Source::Feature::Contract::Struct: one undeclared feature at the place it is tested.

/// One undeclared feature at the place it is tested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureContract {
	/// The feature name.
	pub Name: String,

	/// The file, relative to Mountain's root.
	pub Source: String,

	/// The line, from one.
	pub Line: usize,
}
