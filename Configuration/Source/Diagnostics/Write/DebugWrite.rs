//! # LibraryMountain::Diagnostics::Write::DebugWrite: debug_log line writer

/// Write one `debug_log!` line in the `dev_log!` format to stderr and the
/// session file sink.
#[cfg(feature = "Debug")]
pub fn Fn(Tag:&str, Message:&str) {
	let Formatted = format!("[DEV:{}] {}", Tag.to_uppercase(), Message);

	let _ = std::io::Write::write_fmt(
		&mut std::io::stderr(),
		format_args!("{}\n", Formatted),
	);

	WriteToFile::Fn(&Formatted);
}

#[cfg(feature = "Debug")]
use crate::IPC::DevLog::Sink::WriteToFile;
