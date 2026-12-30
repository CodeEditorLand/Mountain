//! # MountainComposition::Model::Cache: content-addressed memoization for the Model emit stages
//!
//! ## Contract
//!
//! - `Run(Stage, Knowledge, Generated, Outputs, Extra, Directives, Execute)`:
//!   with `LAND_REACTOR_BUILD=1`, delegates to the registry reactor cache in
//!   `Registry::SettleRegistries::Reactor`, keyed by stage name, the semantic
//!   `Knowledge.redb` fingerprint (sealed family digests), the generator source
//!   fingerprint, the extra Model input fingerprint (`Extra(&Workspace)`) and
//!   the output slots. On a matching record whose output exists with the
//!   recorded SHA-256, returns the recorded answer without calling `Execute`
//!   and replays the recorded Cargo directives. Missing or differing outputs
//!   are repaired from the verified content-addressed blob; corrupt records,
//!   missing or corrupt blobs and lock contention fall back to the unchanged
//!   `Execute` path.
//! - `Run_Flagged(...)`: same, but `Execute` returns `(answer, cacheable)`. A
//!   stage that took a non-emitting fallback returns `false` and is never
//!   recorded, so a later hit cannot skip its warning path.
//! - `MUST` leave the default (env unset) path byte-identical: `Run` and
//!   `Run_Flagged` call `Execute` directly without reading or writing the cache
//!   or computing `Extra`.
//! - `Editor_Inputs` fingerprints the `Lower` generator tree that lowers the
//!   Editor plan; `Track_Inputs` fingerprints the Track source tree, the
//!   generated `EffectClaims.rs` read by its predicates, the generated
//!   `MainThreadOwnership.rs` read by the dispatcher's ownership gate and the
//!   `Lower` tree. Both answer `Err` when a present input tree or file cannot
//!   be read; `Run`/`Run_Flagged` then skip the cache and call `Execute`
//!   directly, while absent trees contribute no files.
//! - Model records (`model-editor`, `model-track` manager entries) and
//!   `objects/` share the registry cache directory and the shared manager
//!   lock/collection, so the same eviction and concurrency rules apply.
//!
//! ## Limits
//!
//! - Only `EditorModel.rs` and `TrackModel.rs` are memoized; the `Verify`
//!   stages are read-only checks and stay uncached.
//! - `Track_Inputs` hashes every non-test `.rs` file under
//!   `Element/Mountain/Configuration/Source` plus the generated
//!   `EffectClaims.rs` and `MainThreadOwnership.rs`; it is broader than the
//!   derivation's declared inputs but guarantees any source edit invalidates
//!   the key.
//! - Model outputs are final Eliminate-emitted bytes; a repair writes them
//!   directly (identical bytes) and does not touch the Eliminate emit manifest.
//!
//! Because: lowering the Editor plan and deriving the Track model from the
//! Mountain source tree are pure functions of the store, the generator sources
//! and the Model input trees, and they dominate the Model stage when those
//! inputs did not change.

use std::path::Path;

use Compositional::Build::Build::Struct as Build;

use crate::Registry::SettleRegistries::Reactor::{
	self as Reactor,
	Place,
	Slot,
};

/// Stage name of the Editor model record.
pub(crate) const EDITOR_STAGE:&str = "model-editor";

/// Stage name of the Track model record.
pub(crate) const TRACK_STAGE:&str = "model-track";

/// Output slots of `EmitEditorModel`: `Generated/EditorModel.rs`.
pub(crate) fn Editor_Outputs() -> Vec<Slot> {
	vec![(Place::Generated, "EditorModel.rs")]
}

/// Output slots of `EmitTrackModel`: `Generated/TrackModel.rs`.
pub(crate) fn Track_Outputs() -> Vec<Slot> {
	vec![(Place::Generated, "TrackModel.rs")]
}

/// Extra fingerprint for the Editor model: the Lower generator tree that
/// validates and lowers the Editor plan.
pub(crate) fn Editor_Inputs(Workspace:&Path) -> Result<String, String> {
	Reactor::Extra_Fingerprint(
		Workspace,
		&["Element/Mountain/Lower/Configuration/Source"],
		&[],
	)
}

/// Extra fingerprint for the Track model: the Track source tree, the generated
/// effect-claim table its predicates read and the Lower generator tree.
pub(crate) fn Track_Inputs(Workspace:&Path) -> Result<String, String> {
	Reactor::Extra_Fingerprint(
		Workspace,
		&[
			"Element/Mountain/Lower/Configuration/Source",
			"Element/Mountain/Configuration/Source",
		],
		&[
			"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
			"Element/Mountain/Configuration/Generated/Rest/MainThreadOwnership.rs",
		],
	)
}

/// Memoize one Model emit stage with an extra input fingerprint computed only
/// when the cache is enabled.
///
/// # Errors
///
/// Returns `Execute`'s error unchanged; cache failures never produce an error.
pub(crate) fn Run(
	Stage:&str,

	Knowledge:&Path,

	Generated:&Path,

	Outputs:&[Slot],

	Extra:impl FnOnce(&Path) -> Result<String, String>,

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> Result<usize, String> {
	Run_Flagged(
		Stage,
		Knowledge,
		Generated,
		Outputs,
		Extra,
		Directives,
		|Directives| Execute(Directives).map(|Answer| (Answer, true)),
	)
}

/// `Run` for a stage whose answer carries whether the stage actually wrote a
/// cacheable output.
///
/// # Errors
///
/// Returns `Execute`'s error unchanged; cache failures never produce an error.
pub(crate) fn Run_Flagged(
	Stage:&str,

	Knowledge:&Path,

	Generated:&Path,

	Outputs:&[Slot],

	Extra:impl FnOnce(&Path) -> Result<String, String>,

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<(usize, bool), String>,
) -> Result<usize, String> {
	if !Reactor::Enabled() {
		return Execute(Directives).map(|(Answer, _)| Answer);
	}

	let Some(Context) = Reactor::Context::Of(Generated) else {
		return Execute(Directives).map(|(Answer, _)| Answer);
	};

	let Extra = match Extra(&Context.Workspace) {
		Ok(Extra) => Extra,

		Err(_) => return Execute(Directives).map(|(Answer, _)| Answer),
	};

	Reactor::Run_With_Flagged(
		&Context, Stage, Knowledge, Outputs, &Extra, Directives, Execute,
	)
}

/// `Run` with an explicit context; the testable core without env reads.
pub(crate) fn Run_With(
	Context:&Reactor::Context,

	Stage:&str,

	Knowledge:&Path,

	Outputs:&[Slot],

	Extra:&str,

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> Result<usize, String> {
	Run_With_Flagged(
		Context,
		Stage,
		Knowledge,
		Outputs,
		Extra,
		Directives,
		|Directives| Execute(Directives).map(|Answer| (Answer, true)),
	)
}

/// `Run_Flagged` with an explicit context; the testable core without env reads.
pub(crate) fn Run_With_Flagged(
	Context:&Reactor::Context,

	Stage:&str,

	Knowledge:&Path,

	Outputs:&[Slot],

	Extra:&str,

	Directives:&mut Build,

	Execute:impl FnOnce(&mut Build) -> Result<(usize, bool), String>,
) -> Result<usize, String> {
	Reactor::Run_With_Flagged(
		Context, Stage, Knowledge, Outputs, Extra, Directives, Execute,
	)
}

#[cfg(test)]
mod Tests {
	include!("Cache/Tests.rs");
}
