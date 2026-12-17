//! # Build/Model: editor, track and protocol-authority emitters
//!
//! ## What this is
//!
//! The model emitters Mountain's build script runs before the crate compiles:
//! the `Editor` plan from `Knowledge.redb`, the derived track registration
//! table, the Vine protocol-authority comparison, and the Sky/Pages notice
//! check.
//!
//! ## What it refuses
//!
//! - A missing or stale plan: the plan is read from `Knowledge.redb` and
//!   validated through `Macro::Plan` before it is emitted.
//! - A drifted protocol copy: `Proto/Vine.proto` must match its Vine owner
//!   when the sibling checkout is present.
//! - An unpublished Sky/Pages tree: the build fails naming the missing
//!   artefact rather than silently continuing.

use super::*;

// ===========================================================================
// Editor model: the `Editor` plan is a record in `Knowledge.redb` (no JSON
// file). This script validates it and emits the macro invocation into
// `OUT_DIR`, so `Source/Editor/Model.rs` is ordinary generated Rust and the
// consumer never reads the plan by itself.
//
// The schema check happens here rather than in the macro so a stale plan
// fails with the file name and the version it declared, which is the
// message a reader needs. The macro re-checks the version because it must
// also be safe when a caller feeds it a literal directly.
// ===========================================================================

pub(super) fn EmitEditorModel(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let Plans = Store::Plan::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Plan = Plans
		.iter()
		.find(|Each| Each.Id == "Editor")
		.ok_or("plan `Editor` is absent from Knowledge.redb")?;

	// The schema check and the expansion are one call, because both are
	// decisions about the plan rather than about building. They live in the
	// consumer library where a test exercises them; this script knows only
	// where the plan is and where the output goes.
	let Model = Macro::Plan(&Plan.Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("EditorModel.rs", &format!("{Model}\n"))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

// ===========================================================================
// Track model: `Macro::Track` reads the dispatcher and its domain modules and
// emits the registration table and the derived evidence into `OUT_DIR`. The
// source stays the only authority - there is no frozen copy to go stale - and
// the directory watch means a change to any domain module re-derives it.
// ===========================================================================

// ===========================================================================
// Protocol authority: Vine owns `Proto/Vine.proto`. Mountain ships a copy as a
// bundle resource, so a copy that drifts is a second protocol definition. The
// check runs only when the sibling checkout is present, because a standalone
// Mountain checkout is a supported build and a monorepo-only invariant must not
// break it.
// ===========================================================================

pub(super) fn VerifyProtocolAuthority(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Local = std::path::Path::new("Proto/Vine.proto");

	let Owner = std::path::Path::new("../Vine/Proto/Vine.proto");

	match Owner.exists() {
		true => {},

		false => {
			Directives.Warn(
				"Vine is not checked out beside Mountain; `Proto/Vine.proto` \
				 was not verified against its owner",
			);

			return Ok(());
		},
	}

	match std::fs::read(Local)? == std::fs::read(Owner)? {
		true => {
			// The authoritative schema is a rebuild input: a change to Vine's
			// copy must re-run the comparison, not wait for another trigger.
			Directives.Watch("../Vine/Proto/Vine.proto");

			Ok(())
		},

		false => {
			Err("`Proto/Vine.proto` differs from `../Vine/Proto/Vine.proto`: \
			     Vine owns the schema and Mountain ships a copy. Copy the \
			     owner's bytes instead of editing the copy here."
				.into())
		},
	}
}

pub(super) fn EmitTrackModel(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest.rs");
	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest");

	let RootDirectory = std::env::var("CARGO_MANIFEST_DIR")?;

	let Root = std::path::Path::new(&RootDirectory);

	let Model = Macro::Track::Emit::Fn(Root)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Every file the derivation read is a rebuild input. A derivation that
	// reads a file it does not declare is a stale model waiting for a rebuild
	// that never comes.
	for Each in &Model.Input {
		Directives.Watch(Each);
	}

	// Rewrite only when the bytes change: touching the file forces every
	// consumer to rebuild for a model that is identical.
	Store::Emit::Out("TrackModel.rs", &format!("{}\n", Model.Text))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

// ===========================================================================
// Notice: Mountain waits for Sky/Pages. The build polls the store and refuses
// naming the missing artefact, so a Mountain build cannot silently run on a
// tree Sky has not published yet.
// ===========================================================================

pub(super) fn VerifyNotice() -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return Ok(());
	}

	let Needs = [Store::Poll::Need { From:"Sky", Kind:"Pages", Variant:"" }];

	let Readiness = Store::Poll::Fn(Knowledge, &Needs)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	if !Readiness.Ready {
		return Err(format!(
			"Mountain waits for: {}",
			Readiness.Waiting.join(", ")
		)
		.into());
	}

	Ok(())
}
