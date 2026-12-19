//! # ObservationMain: publish one Track observation
//!
//! ## What this is
//!
//! A local command: derive Mountain's Track model from a checkout and write it
//! as an export.
//!
//! ## Why it exists
//!
//! The export is a separate act from the build. `Build.rs` materialises local
//! code into `OUT_DIR` and nothing else; publishing an observation that another
//! Element will ingest is a decision, made by a person or a parent build, with
//! a path in hand.
//!
//! ## What it refuses
//!
//! - A default path: both the root and the destination are required, so an
//!   export never lands somewhere unstated.
//! - A partial model: a derivation error is reported, and nothing is written.
//!
//! Usage: `cargo run -p Lower --bin ObservationMain -- <MountainRoot> <Out>`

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

/// Derive and write one observation.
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
