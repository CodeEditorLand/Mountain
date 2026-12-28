//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::StripRepaintBlocks: remove ConPTY repaint blocks from replay data
//!
//! ## Contract
//!
//! - `Fn(<Data>) -> Vec<u8>`: removes self-contained Windows ConPTY
//!   screen-repaint blocks from a replay copy. A block starts with
//!   `ESC[?25l ESC[H` (hide cursor + home) and ends with `ESC[?25h`
//!   (show cursor). Bytes outside blocks are preserved byte-for-byte.
//! - A block whose terminator is missing (truncated at the replay buffer cap)
//!   drops the unterminated tail from its start marker.
//! - A cursor-hide sequence not followed by `ESC[H` (for example the initial
//!   prompt setup) is not a repaint block and is preserved.
//!
//! ## Limits
//!
//! - Intended for the raw PTY replay copy only; live terminal output still
//!   carries the original repaint sequences.

const HideAndHome:&[u8] = b"\x1b[?25l\x1b[H";

const ShowCursor:&[u8] = b"\x1b[?25h";

/// Strips self-contained ConPTY screen-repaint blocks from replay data.
pub(crate) fn Fn(Data:&[u8]) -> Vec<u8> {
	let mut Clean:Vec<u8> = Vec::with_capacity(Data.len());

	let mut Index = 0usize;

	while Index < Data.len() {
		let Some(RelativeStart) =
			FindBytes(&Data[Index..], HideAndHome)
		else {
			Clean.extend_from_slice(&Data[Index..]);

			break;
		};

		let Start = Index + RelativeStart;

		Clean.extend_from_slice(&Data[Index..Start]);

		let BodyStart = Start + HideAndHome.len();

		match FindBytes(&Data[BodyStart..], ShowCursor) {
			Some(RelativeEnd) => {
				Index = BodyStart + RelativeEnd + ShowCursor.len();
			},

			None => {
				// Truncated repaint tail: nothing after the start marker can
				// be trusted as original content.
				break;
			},
		}
	}

	Clean
}

/// Finds the first occurrence of `Needle` in `Haystack`.
fn FindBytes(Haystack:&[u8], Needle:&[u8]) -> Option<usize> {
	if Needle.is_empty() || Haystack.len() < Needle.len() {
		return None;
	}

	Haystack
		.windows(Needle.len())
		.position(|Window| Window == Needle)
}

#[cfg(test)]
mod Tests {
	use super::Fn as StripRepaintBlocks;

	fn Lines(Range:std::ops::RangeInclusive<u32>) -> String {
		Range
			.map(|Sequence| format!("PTY_REPLAY_SEQ:{Sequence}\r\n"))
			.collect()
	}

	fn Repaint(Range:std::ops::RangeInclusive<u32>) -> String {
		let mut Block = String::from("\x1b[?25l\x1b[H");

		for Sequence in Range {
			Block.push_str(&format!(
				"PTY_REPLAY_SEQ:{Sequence}\x1b[K\r\n"
			));
		}

		Block.push_str("\x1b[K\x1b[32;1H\x1b[?25h");

		Block
	}

	#[test]
	fn PlainOutputIsUnchanged() {
		let Original = format!(
			"\x1b[?9001h\x1b[?25l\x1b[m\x1b[K\r\n{}",
			Lines(0..=100)
		);

		assert_eq!(
			StripRepaintBlocks(Original.as_bytes()),
			Original.as_bytes()
		);
	}

	#[test]
	fn CapturedConPTYRepaintBlockIsRemoved() {
		let Original = format!("prompt\r\n{}", Lines(0..=99));

		let Contaminated = format!(
			"{Original}{}",
			Repaint(69..=99)
		);

		let Cleaned = String::from_utf8(StripRepaintBlocks(
			Contaminated.as_bytes(),
		))
		.expect("utf8");

		assert_eq!(Cleaned, Original);
	}

	#[test]
	fn MultipleBlocksPreserveContentBetweenThem() {
		let Input = format!(
			"before\r\n{}middle\r\n{}tail\r\n",
			Repaint(1..=3),
			Repaint(4..=6)
		);

		let Cleaned = String::from_utf8(StripRepaintBlocks(
			Input.as_bytes(),
		))
		.expect("utf8");

		assert_eq!(Cleaned, "before\r\nmiddle\r\ntail\r\n");
	}

	#[test]
	fn UnterminatedRepaintTailIsDropped() {
		let Input = b"before\r\n\x1b[?25l\x1b[Hpartial repaint without show";

		assert_eq!(
			StripRepaintBlocks(Input),
			b"before\r\n".to_vec()
		);
	}

	#[test]
	fn CursorHideWithoutHomeIsPreserved() {
		let Input = b"\x1b[?25lhello\x1b[?25h";

		assert_eq!(StripRepaintBlocks(Input), Input.to_vec());
	}
}
