//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::FormatBytes: FormatBytes

use serde::Deserialize;
use serde::Serialize;

/// Formats a byte count into a human-readable string.
pub(in super::super) fn Fn(Bytes:usize) -> String {
	const Units:&[&str] = &["B", "KB", "MB", "GB"];

	if Bytes == 0 {
		return "0 B".to_string();
	}

	let mut Size = Bytes as f64;

	let mut MutIndex = 0usize;

	while Size >= 1024.0 && MutIndex < Units.len() - 1 {
		Size /= 1024.0;

		MutIndex += 1;
	}

	format!("{:.2} {}", Size, Units[MutIndex])
}
