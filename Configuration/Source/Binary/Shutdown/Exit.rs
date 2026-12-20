//! # Mountain::Binary::Shutdown::Exit: the modelled exit funnel
//!
//! ## Contract
//!
//! - `Fn(<App>, <Id>, <Code>)`: looks `<Id>` up in the generated terminal
//!   registry (`Generated/Terminals.rs`, emitted from `Store::Terminal`), logs
//!   the row and its cleanup order, then exits with `<Code>` via `App.exit` and
//!   `std::process::exit`.
//! - `MUST` log an unknown `<Id>` as a warning and still exit with `<Code>`
//!   (mechanism: the `match` arms fall through to the exit calls).
//! - `MUST` be the exit path for lifecycle shutdown and `nativeHost:exit`.
//!
//! ## Limits
//!
//! - CLI queries (`--version`, `--help`) exit directly in `Binary::Main::Entry`
//!   without passing through this funnel.
//! - Does not validate `<Code>` or wait for pending work before exiting.

#![allow(non_snake_case)]

include!("../../Generated/Terminals.rs");

/// Logs the terminal row for `Id` and exits the process with `Code`.
///
/// An unknown `Id` is logged as a warning before the exit calls still run.
pub fn Fn(App:&tauri::AppHandle, Id:&str, Code:i32) {

	match Terminal(Id) {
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
				Id
			)
		},
	}

	App.exit(Code);

	std::process::exit(Code);
}
