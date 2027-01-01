//! # LibraryMountain::ProcessManagement::NodeResolver::Support::CheckMinMajor: Node version warning
//!
//! ## Contract
//!
//! - `Fn(<VersionString>)`: parses the major version after trimming a leading
//!   `v` and logs a warning when it is below `Require` (default 20).
//! - `MUST NOT` fail or block the Cocoon spawn; the check only logs.
//! - Refuses an unparseable version string by returning silently without
//!   logging (mechanism: `M!(Take_Ok_Or(..., return))`).
//!
//! ## Limits
//!
//! - Does not enforce the minimum version or change the resolved binary.
//! - Does not warn when `Require` itself is unparseable; it falls back to 20.

/// Warns when `VersionString` has a major version below `Require`.
pub fn Fn(VersionString:&str) {

	let Trimmed = VersionString.trim_start_matches('v');

	let MajorToken = Trimmed.split('.').next().unwrap_or("");

	let Major:u32 = M!(Take_Ok_Or(MajorToken.parse(), Value, _, return));

	let Required:u32 = Hosted::Environment::Read::String("Require")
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

use crate::dev_log;
