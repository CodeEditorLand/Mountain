//! # Mountain::Lower::Build: emit the package version and build identity
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: emits
//!   `CARGO_PKG_VERSION` from the manifest and the identity directives
//!   (`LAND_BUILD_IDENTITY`, `LAND_BUILD_IDENTITY_JSON`) for this package.
//! - `MUST` derive the identity through `Identity::Emit::Fn`, so the watch list
//!   and the hashed list are the same list.
//! - Refuses an unreadable manifest or an identity capture failure (mechanism:
//!   `Result` propagated with `?`).
//!
//! ## Limits
//!
//! - Does not own the identity derivation; the `Identity` crate owns it.
//! - Does not decide the package version; it only requires `Cargo.toml` to
//!   state one.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Compositional::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Compositional::Environment::Package_Boilerplate(&mut Directives)?;

	let Package = std::env::current_dir()?;

	Identity::Emit::Fn(&mut Directives, &Package)?;

	Directives.Emit()?;

	Ok(())
}
