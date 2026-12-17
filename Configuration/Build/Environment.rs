//! # Build/Environment: environment prewarm
//!
//! ## What this is
//!
//! Emits the resolved `.env.Land*` rows as build directives and writes the
//! generated `Environment.rs` into `OUT_DIR`.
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
	for (Key, Value) in Backplane::Environment::Prewarm_Rows(Environment, Discovered)
	{
		Directives.Set(&Key, &Value);
		Directives.Watch_Env(&Key);
	}

	let Text = Backplane::Environment::Prewarm_Text(Environment, Discovered);

	Store::Emit::Out("Environment.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}
