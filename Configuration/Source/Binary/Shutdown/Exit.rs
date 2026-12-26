//! # LibraryMountain::Binary::Shutdown::Exit: the modelled exit funnel
//!
//! ## Contract
//!
//! - `Fn(<App>, <ID>, <Code>)`: looks `<ID>` up in the generated terminal
//!   registry (`Generated/Rest/Terminals.rs`, emitted from
//!   `Store::Lifecycle::Terminal`), logs the row and its cleanup order,
//!   releases the single-instance lockfile
//!   (`SingleInstance::Lock::Release::Fn`, which removes it only when its token
//!   is still this process's), then exits with `<Code>` via `App.exit` and
//!   `std::process::exit`.
//! - `MUST` log an unknown `<ID>` as a warning and still exit with `<Code>`
//!   (mechanism: the `match` arms fall through to the exit calls).
//! - `MUST` be the exit path for lifecycle shutdown and `nativeHost:exit`.
//!
//! ## Limits
//!
//! - CLI queries (`--version`, `--help`) exit directly in `Binary::Main::Entry`
//!   without passing through this funnel.
//! - Does not validate `<Code>` or wait for pending work before exiting.

#![allow(non_snake_case)]

include!("../../../Generated/Rest/Terminals.rs");

/// Logs the terminal row for `ID` and exits the process with `Code`.
///
/// An unknown `ID` is logged as a warning before the exit calls still run.
pub fn Fn(App:&tauri::AppHandle, ID:&str, Code:i32) {

	match Terminal(ID) {
		Some(One) => {
			dev_log!(
				"lifecycle",

				"[Exit] {} owner={} kind={} trigger={} code={} cleanup={}",

				One.0,

				One.1,

				One.2,

				One.3,

				One.4,

				One.5.join(" -> ")
			)
		},

		None => {
			dev_log!(
				"lifecycle",

				"warn: [Exit] unknown terminal `{}`; refusing an unmodelled \
				 exit",
				ID
			)
		},
	}

	// `std::process::exit` below skips destructors, so release the
	// single-instance lockfile explicitly; a crash still leaves a stale file
	// that the next launch detects through the failed loopback handshake.
	crate::Binary::Host::SingleInstance::Lock::Release::Fn();

	App.exit(Code);

	std::process::exit(Code);
}
