//! # LibraryMountain::Diagnostics::Write::ResearchPreviewWrite: preview line writer

/// Write one `ResearchPreview!` line to stderr and the session file sink.
#[cfg(feature = "ResearchPreview")]
pub fn Fn(Tag:&str, Message:&str) {
	let Formatted = format!("[PREVIEW:{}] {}", Tag.to_uppercase(), Message);

	let _ = std::io::Write::write_fmt(
		&mut std::io::stderr(),
		format_args!("{}\n", Formatted),
	);

	WriteToFile::Fn(&Formatted);
}

#[cfg(feature = "ResearchPreview")]
use crate::IPC::DevLog::Sink::WriteToFile;
