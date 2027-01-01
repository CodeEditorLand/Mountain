//! # LibraryMountain::Binary::Initialize::PanicHook: process-wide panic hook
//!
//! ## Contract
//!
//! - `Install()`: replaces the panic hook with one that writes the panic
//!   message, source location and thread name to stderr (best-effort), to
//!   `<app-data>/logs/Mountain.panic.log` (or the temp fallback when app data
//!   is unresolved) and to the Mountain dev log
//!   (`IPC::DevLog::Sink::WriteToFile`), appends a captured backtrace when
//!   `RUST_BACKTRACE` is set and non-`0`, then delegates to the previous hook.
//! - The dedicated panic log is independent of the `log` crate and the dev-log
//!   feature gates, so a panic raised while logging to a closed stdout/stderr
//!   pipe is still recorded before `panic = "abort"` terminates the process.
//! - `MUST` preserve default abort/unwind behaviour: the previous hook is
//!   always called last.
//!
//! ## Limits
//!
//! - Does not prevent recursion if the previous hook panics; it contains no
//!   explicit panic path of its own.
//! - Calling `Install` more than once chains another wrapper around the current
//!   hook.
//!
//! Because: a GUI build launched from Finder has no visible stderr and
//! `dev_log!` is compiled out in release builds, so the hook puts panics on the
//! same file stream every other diagnostic uses.

/// Installs the process-wide panic hook, chaining to the previously installed
/// hook. Calling it again wraps the current hook, so it is meant to be called
/// once at boot.
pub fn Install() {

	let Previous = panic::take_hook();

	panic::set_hook(Box::new(move |Info| {
		let Message = match Info.payload().downcast_ref::<&str>() {
			Some(Text) => (*Text).to_string(),

			None => {
				match Info.payload().downcast_ref::<String>() {
					Some(Text) => Text.clone(),

					None => "non-string panic payload".to_string(),
				}
			},
		};

		let Line = format!(
			"[PANIC] at {} (thread '{}'): {}",

			(match Info.location() {
				Some(Where) => {
					format!(
						"{}:{}:{}",

						Where.file(),

						Where.line(),

						Where.column()
					)
				},

				None => "unknown location".to_string(),
			}),

			thread::current().name().unwrap_or("<unnamed>").to_string(),

			Message
		);

		Hosted::BestEffort_Stderr!("{}\n", Line);

		crate::IPC::DevLog::Sink::WriteToFile::Fn(&Line);

		Persist(&Line);

		match Hosted::Environment::Read::String("RUST_BACKTRACE") {
			Some(Value) if Value != "0" => {
				let Text = format!(
					"[PANIC] backtrace:\n{}",

					Backtrace::force_capture()
				);

				Hosted::BestEffort_Stderr!("{}\n", Text);

				crate::IPC::DevLog::Sink::WriteToFile::Fn(&Text);

				Persist(&Text);
			},

			_ => {},
		}

		Previous(Info);
	}));
}

/// Appends one panic record to the dedicated panic log, ignoring I/O errors.
///
/// This path deliberately bypasses the `log` crate, the dev-log mutex and the
/// panic hook's stderr writes: a panic raised by the logger while stdout and
/// stderr are closed must still leave a durable record.
fn Persist(Line:&str) {

	let Directory = match crate::IPC::DevLog::Path::AppDataPrefix::Fn() {
		Some(Prefix) => {
			std::path::PathBuf::from(Prefix)
				.join(Common::Profile::Layout::Runtime::LogsDirectory::Const)
		},

		None => std::env::temp_dir().join("land-editor-logs"),
	};

	if let Err(Why) = std::fs::create_dir_all(&Directory) {
		Hosted::BestEffort_Stderr!(
			"Mountain panic log directory {}: {Why}\n",

			Directory.display()
		);
	}

	let Ok(mut File) = std::fs::OpenOptions::new()
		.create(true)
		.append(true)
		.open(Directory.join("Mountain.panic.log"))

	else {
		return;
	};

	use std::io::Write as _;

	let _ = File.write_all(Line.as_bytes());

	if !Line.ends_with('\n') {
		let _ = File.write_all(b"\n");
	}

	let _ = File.flush();
}

use std::{backtrace::Backtrace, panic, thread};
