//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Constant_Time_Equal: constant-time byte comparison
//!

/// Constant-time byte comparison.
pub(super) fn Fn(Left:&[u8], Right:&[u8]) -> bool {
	if Left.len() != Right.len() {
		return false;
	}

	Left.iter().zip(Right).fold(0u8, |Acc, (A, B)| Acc | (A ^ B)) == 0
}
