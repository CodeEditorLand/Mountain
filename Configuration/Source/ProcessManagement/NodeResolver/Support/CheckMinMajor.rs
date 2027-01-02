//! # LibraryMountain::ProcessManagement::NodeResolver::Support::CheckMinMajor: Node version warning
//!
//! ## Contract
//!
//! - `Fn(<VersionString>)`: parses the major version after trimming a leading
//!   `v` and logs a warning when it is below the shared runtime Node minimum
//!   (`Hosted::Environment::Toolchain::Requirement::Node_Minimum`, default
//!   major 20, `Require` environment override).
//! - `MUST NOT` fail or block the Cocoon spawn; the check only logs.
//! - Refuses an unparseable version string by returning silently without
//!   logging (mechanism: `Node_Minimum_Warning` returns `None`).
//!
//! ## Limits
//!
//! - Does not enforce the minimum version or change the resolved binary.
//! - Does not warn when `Require` itself is unparseable; the shared policy
//!   falls back to the default major.

/// Warns when `VersionString` has a major version below the runtime minimum.
pub fn Fn(VersionString: &str) {
	let Override = Hosted::Environment::Read::String(
		Hosted::Environment::Toolchain::Requirement::Node_Minimum_Override,
	);

	let Warning = Hosted::Environment::Toolchain::Requirement::Node_Minimum_Warning(
		VersionString,
		Override.as_deref(),
	);

	if let Some(Required) = Warning {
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
