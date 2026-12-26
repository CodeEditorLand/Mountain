//! # Protocol::Wire::Encoding::Found::Struct: the keys a walk collects.

/// The keys a walk collects.
pub(crate) struct Struct<'a> {

	/// Keys collected in source order.
	pub(crate) Keys:&'a mut Vec<String>,
}
