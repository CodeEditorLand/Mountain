//! # LibraryMountain::IPC::DevLog::Sink::InitEager: eager dev-log sink init
//!
//! ## Contract
//!
//! - `Fn()`: calls `WriteToFile::InitFileSink::Fn()` and discards the result,
//!   forcing lazy sink creation before the first log line, then installs
//!   `Legacy_Sink` as the process-wide `Hosted::Diagnostic::Log` sink.
//! - `MUST` be safe to call repeatedly (`WriteToFile::InitFileSink::Fn` is
//!   backed by `OnceLock`; `Set_Sink` is idempotent).
//! - `Legacy_Sink(Record)`: derives the legacy tag from the record's code via
//!   `Hosted::Diagnostic::Log::Legacy_Tag`, renders the legacy body and hands
//!   it to `dev_log!`, so `Trace` tag gating, `Trace=short` aliasing/dedup and
//!   the session file sink keep applying to migrated structured call sites.
//!
//! ## Limits
//!
//! - Initialisation errors are ignored; this does not guarantee a sink exists.

/// Initialise the dev-log file sink eagerly; errors are ignored.
pub fn Fn() {

	let _ = WriteToFile::InitFileSink::Fn();

	::Hosted::Diagnostic::Log::Set_Sink(Some(Legacy_Sink));
}

/// Forward a structured diagnostic record to the legacy `dev_log!` output.
fn Legacy_Sink(Record:&::Hosted::Diagnostic::Record) {

	let Some(Tag) = ::Hosted::Diagnostic::Log::Legacy_Tag(Record.Code) else {
		return;
	};

	let Body = ::Hosted::Diagnostic::Log::Render_Legacy_Body(Record);

	crate::dev_log!(Tag, "{}", Body);
}

use crate::IPC::DevLog::Sink::WriteToFile;
