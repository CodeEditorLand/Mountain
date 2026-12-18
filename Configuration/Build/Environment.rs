//! # Build/Environment: environment prewarm
//!
//! ## What this is
//!
//! Emits the resolved `.env.Land*` rows as build directives and writes the
//! generated `Environment.rs` into `Generated/Environment.rs`.
//!
//! ## What it refuses
//!
//! - A silent prewarm: every row is both set and watched, so a change to the
//!   resolved environment re-runs the build script.

use std::collections::BTreeSet;

use super::*;

pub(super) fn PrewarmEnvironment(
	Directives:&mut Build,

	Environment:&std::collections::BTreeMap<String, String>,

	Discovered:&BTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	let Text =
		Connective::Environment::Prewarm(Directives, Environment, Discovered);

	Out("Environment.rs", &Text)?;

	Ok(())
}
