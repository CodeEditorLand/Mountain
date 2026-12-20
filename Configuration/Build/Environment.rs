//! # Build/Environment: environment prewarm
//!
//! ## Contract
//!
//! - `PrewarmEnvironment(<Directives>, <Environment>, <Discovered>) ->
//!   Result<(), Box<dyn std::error::Error>>`: emits the resolved `.env.Land*`
//!   rows as build directives and writes `Generated/Environment.rs`.
//! - `MUST` set and watch every prewarmed row so a resolved-environment change
//!   re-runs the build script.
//!
//! ## Limits
//!
//! - Does not resolve the environment; the caller supplies the resolved map and
//!   discovered keys.

use bbtree::unsync::BBTreeSet;

use super::*;

/// Emits the resolved environment rows as build directives and writes
/// `Generated/Environment.rs`.
///
/// # Errors
///
/// Returns an error when the generated file cannot be written.
pub(super) fn PrewarmEnvironment(
	Directives:&mut Build,

	Environment:&bbtree::unsync::BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	Out(
		"Environment.rs",
		&Compositional::Environment::Prewarm(
			Directives,
			Environment,
			Discovered,
		),
	)?;

	Ok(())
}
