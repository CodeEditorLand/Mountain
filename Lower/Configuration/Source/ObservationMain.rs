//! # ObservationMain: publish one Track observation
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: accepts
//!   `<MountainRoot> <OutPath> [<EditorRoot>]`, derives the Track model from
//!   `<MountainRoot>`, renders the observation text with
//!   `Lower::Track::Observation::Fn`, writes it plus a trailing newline to
//!   `<OutPath>` and prints the binding count.
//! - `MUST` require both the root and destination arguments; a missing or extra
//!   argument returns the usage error.
//! - `MUST NOT` write on a derivation error: the model is derived before the
//!   file is opened.
//!
//! ## Limits
//!
//! - No default path: both root and destination are required.
//! - Does not create parent directories and does not write atomically; an IO
//!   error is returned after the write attempt.
//! - Invocation: `cargo run -p Lower --bin ObservationMain -- <MountainRoot>
//!   <OutPath> [<EditorRoot>]`.
//!
//! Because: the build materialises local code into `OUT_DIR` only; publishing
//! an observation is a separate act with an explicit destination.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

use std::path::Path;

/// Derives the Track model and writes one observation file.
///
/// # Errors
///
/// Returns an error for a bad argument count, a model derivation failure, an
/// observation rendering failure, or an IO failure writing `<OutPath>`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	let Arguments:Vec<String> = std::env::args().skip(1).collect();

	let (Root, Out, Upstream) = match Arguments.as_slice() {
		[Root, Out] => (Root, Out, None),

		[Root, Out, Upstream] => (Root, Out, Some(Path::new(Upstream))),

		_ => {
			return Err("usage: ObservationMain <MountainRoot> <OutPath> \
			            [<EditorRoot>]"
				.into());
		},
	};

	let Root = Path::new(Root);

	let Model =
		Lower::Track::Derive::Fn(Root).map_err(|Each| Each.join("\n"))?;

	let Text = Lower::Track::Observation::Fn(Root, &Model, Upstream)?;

	std::fs::write(Out, format!("{Text}\n"))?;

	println!("{Out}: {} bindings", Model.Provider.len() + Model.Delegate.len());

	Ok(())
}
