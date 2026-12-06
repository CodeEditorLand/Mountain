use serde_json::Value;
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://language/configure",
		&Params,
	);
}
