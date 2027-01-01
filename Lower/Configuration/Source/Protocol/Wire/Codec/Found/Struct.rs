//! # Protocol::Wire::Codec::Found::Struct: the keys a walk collects.

/// The keys a walk collects.
pub(crate) struct CodecFoundRow<'a> {

	/// Keys collected in first-seen order.
	pub(crate) Keys:&'a mut Vec<String>,
}
