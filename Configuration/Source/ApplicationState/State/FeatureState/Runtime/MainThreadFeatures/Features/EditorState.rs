//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState: EditorState

/// Editor registries: tabs, groups, insets, decorations and text editors.
pub struct FeaturesEditorState {
	/// Stable tab id -> `{ id, groupId, index, uri, label, active, dirty,
	/// pinned, preview }`.
	pub Tabs: Registry,

	/// Group id -> `{ id, index, active, isActive, viewColumn (1-based), tabs,
	/// activeTab }`; `tabs` holds `{ id, label, uri }` refs in visual order.
	pub Groups: Registry,

	/// Inset handle -> `{ handle, editorId, html, options, messages }`.
	pub Insets: Registry,

	/// Decoration type key -> options.
	pub DecorationTypes: Registry,

	/// Text-editor id -> `{ id, uri, visible, viewColumn, options, selections,
	/// reveal }`.
	pub TextEditors: Registry,

	/// Text-editor id -> diff information.
	pub DiffInformation: Registry,

	/// Monotonic tab id counter.
	pub NextTabID: IDCounter,

	/// Monotonic inset id counter.
	pub NextInsetID: IDCounter,

	/// Monotonic editor-group id counter.
	pub NextGroupID: IDCounter,
}

pub mod ImplDefault;

/// Editor-state reactor tests (only compiled under `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod Reactor;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::CoreIDCounterRow as IDCounter;
