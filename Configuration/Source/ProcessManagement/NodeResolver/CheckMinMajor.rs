//! # Mountain::ProcessManagement::NodeResolver::CheckMinMajor
//!
//! ## What this is
//!
//! Warns when the resolved Node's major version is below the `Require` env var
//! (default 20); it never fails the spawn because Cocoon's bundled code mostly
//! degrades gracefully on older engines and operators may experiment on
//! unreleased Node without a hard gate.
//!
//! ## What it refuses
//!
//! - An unparseable version string: returns without logging.

use crate::dev_log;

/// Public entry point for this module.
pub fn Fn(VersionString:&str) {
	let Trimmed = VersionString.trim_start_matches('v');

	let MajorToken = Trimmed.split('.').next().unwrap_or("");

	let Major:u32 = match MajorToken.parse() {
		Ok(Value) => Value,

		Err(_) => return,
	};

	let Required:u32 = std::env::var("Require")
		.ok()
		.and_then(|Raw| Raw.parse().ok())
		.unwrap_or(20);

	if Major < Required {
		dev_log!(
			"cocoon",
			"warn: [NodeResolver] Node {} is below Require={}; extension host \
			 may fail to boot. Override via Pick or upgrade Node.",
			VersionString,
			Required
		);
	}
}
