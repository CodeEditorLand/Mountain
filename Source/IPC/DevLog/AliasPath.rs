//! Replace the long Tauri app-data prefix with `$APP` so
//! `Trace=short` lines stay readable.

use crate::IPC::DevLog::AppDataPrefix;

pub fn Fn(Input:&str) -> String {
	match AppDataPrefix::Fn() {
	Some(Prefix) => {
			Input.replace(Prefix, "$APP")
	
	},

	None => {
			Input.to_string()
	
	}}
}
