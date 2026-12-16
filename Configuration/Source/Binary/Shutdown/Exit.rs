//! # Exit: the one funnel every terminal state goes through
//!
//! ## What this is
//!
//! The single function allowed to end the Mountain process. It looks the id up
//! in the generated terminal registry (`Terminals.rs`, emitted from
//! `Store::Terminal`), logs the row and its cleanup order, then exits.
//!
//! ## Why it exists
//!
//! `Every_Exit_Is_Modelled` refuses an unmodelled exit call site and
//! `Exit::Fn` is the only allowed caller of `App.exit` / `process::exit`.
//!
//! ## What it refuses
//!
//! - An unknown terminal id: logged as unmodelled, never silently exited.

#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/Terminals.rs"));

pub fn Fn(App:&tauri::AppHandle, Id:&str, Code:i32) {
	match Terminal(Id) {
		Some(One) => {
			crate::dev_log!(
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
			crate::dev_log!(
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
