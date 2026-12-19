//! # Mountain::Binary::Initialize::PanicHook
//!
//! ## What this is
//!
//! Process-wide panic hook installed before the Tokio runtime and the Tauri
//! event loop start: `Install` writes the panic message, source location and
//! thread name to stderr and to the Mountain dev log
//! (`IPC::DevLog::WriteToFile`), appends a captured backtrace when
//! `RUST_BACKTRACE` is set, then delegates to the previous hook so default
//! abort/unwind behaviour is preserved.
//!
//! ## Why it exists
//!
//! A GUI build launched from Finder has no visible stderr, and `dev_log!` is
//! compiled out in release builds, so a panic previously vanished without a
//! trace in `Mountain.dev.log`. The hook puts panics on the same file stream
//! every other diagnostic uses, in both debug and release builds.
//!
//! ## What it refuses
//!
//! - A panic inside the hook itself: every step is fallible-tolerant (ignored
//!   results, no unwrap), so the hook never recurses or masks the original
//!   panic.

use std::{backtrace::Backtrace, env, panic, thread};

/// Installs the panic hook once. Calling it again replaces the hook with a new
/// one chained to the current hook, so it is meant to be called once at boot.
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

		let Location = match Info.location() {
			Some(Where) => {
				format!("{}:{}:{}", Where.file(), Where.line(), Where.column())
			},

			None => "unknown location".to_string(),
		};

		let Thread =
			thread::current().name().unwrap_or("<unnamed>").to_string();

		let Line = format!(
			"[PANIC] at {} (thread '{}'): {}",
			Location, Thread, Message
		);

		eprintln!("{}", Line);

		crate::IPC::DevLog::WriteToFile::Fn(&Line);

		match env::var("RUST_BACKTRACE") {
			Ok(Value) if Value != "0" => {
				let Captured = Backtrace::force_capture();

				let Text = format!("[PANIC] backtrace:\n{}", Captured);

				eprintln!("{}", Text);

				crate::IPC::DevLog::WriteToFile::Fn(&Text);
			},

			_ => {},
		}

		Previous(Info);
	}));
}
