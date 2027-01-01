//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabSnapshot: one tab in the mirrored tab model

/// One tab in the mirrored tab model: the stable ext-host tab id plus the
/// fields carried by vanilla `ITabDTO`.
#[derive(Clone)]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) struct TabTabSnapshot {
	pub(super) ID: String,

	pub(super) Label: String,

	pub(super) URI: String,

	pub(super) IsActive: bool,

	pub(super) IsDirty: bool,

	pub(super) IsPinned: bool,

	pub(super) IsPreview: bool,

	/// Vanilla `AnyInputDTO` (`kind` + per-kind URI/viewType fields) as sent
	/// by Sky. Absent for legacy snapshots; Cocoon then infers a text input
	/// from `uri` (or `UnknownInput` when there is none).
	pub(super) Input: Option<Value>,
}

use serde_json::Value;
