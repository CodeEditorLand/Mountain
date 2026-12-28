//! # LibraryMountain::VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets: line-start byte offsets

/// Pre-compute the byte offset of the start of every line in `Source`.
/// The returned vec always has at least one entry (`[0]`).
pub(crate) fn Fn(Source:&str) -> Vec<usize> {

	let mut Offsets = Vec::with_capacity(Source.len() / 40 + 1);

	Offsets.push(0);

	for (Index, Byte) in Source.bytes().enumerate() {
		if Byte == b'\n' {
			Offsets.push(Index + 1);
		}
	}

	Offsets
}
