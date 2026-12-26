//! # LibraryMountain::Binary::Initialize::PanicHook: process-wide panic hook
//!
//! ## Contract
//!
//! - `Install()`: replaces the panic hook with one that writes the panic
//!   message, source location and thread name to stderr and to the Mountain dev
//!   log (`IPC::DevLog::Sink::WriteToFile`), appends a captured backtrace when
//!   `RUST_BACKTRACE` is set and non-`0`, then delegates to the previous hook.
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

		eprintln!("{}", Line);

		crate::IPC::DevLog::Sink::WriteToFile::Fn(&Line);

		match env::var("RUST_BACKTRACE") {
			Ok(Value) if Value != "0" => {
				let Text = format!(
					"[PANIC] backtrace:\n{}",

					Backtrace::force_capture()
				);

				eprintln!("{}", Text);

				crate::IPC::DevLog::Sink::WriteToFile::Fn(&Text);
			},

			_ => {},
		}

		Previous(Info);
	}));
}

use std::{backtrace::Backtrace, env, panic, thread};
