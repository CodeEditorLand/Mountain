//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopySetDirty: mark a URI dirty or clean
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `workingCopy:setDirty`; marks the URI in argument 0 dirty when argument 1
//!   is `true` (default `true`), removes it otherwise, and returns `null`.
//! - `MUST` treat a missing or non-boolean second argument as `true`
//!   (mechanism: `ArgBoolTrue`).
//! - Refuses a missing or non-string URI by returning `"workingCopy:setDirty
//!   requires uri"` (mechanism: `M!`/`Require`).
//!
//! ## Limits
//!
//! - Does not validate the URI or check whether a working copy exists.
//! - Writes in-memory state only; nothing is persisted.

/// Marks the URI in argument 0 dirty or clean.
///
/// # Errors
///
/// Returns `workingCopy:setDirty requires uri` when argument 0 is missing or
/// not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("workingCopy:setDirty requires uri")
	)?;

	let Dirty = ArgBoolTrue(&Arguments, 1);

	#[cfg(not(feature = "ReactorDocuments"))]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.WorkingCopy
		.SetDirty(URI, Dirty);

	#[cfg(feature = "ReactorDocuments")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.WorkingCopy
		.SetDirty(URI, Dirty)
		.await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:WorkingCopySetDirty",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgBoolTrue::Fn as ArgBoolTrue,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
