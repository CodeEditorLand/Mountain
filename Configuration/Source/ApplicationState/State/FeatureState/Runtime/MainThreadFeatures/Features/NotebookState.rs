//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState: NotebookState

/// Notebook registries: documents, editors, kernels, executions and
/// serializers.
pub struct FeaturesNotebookState {
	/// Document URI key -> `{ uri, viewType, cells, version, dirty }`.
	pub Documents: Registry,

	/// Editor id -> `{ id, uri, viewType, selections, visibleRanges, ... }`.
	pub Editors: Registry,

	/// Kernel handle -> kernel data.
	pub Kernels: Registry,

	/// Detection-task handle -> `{ handle, viewType }`.
	pub KernelDetectionTasks: Registry,

	/// Source-action-provider handle -> `{ handle, viewType }`.
	pub KernelSourceActionProviders: Registry,

	/// Source-action-provider event handle -> change counter.
	pub KernelSourceActions: Registry,

	/// Cell-execution handle -> execution state and updates.
	pub Executions: Registry,

	/// Notebook-execution handle -> execution state.
	pub NotebookExecutions: Registry,

	/// Variable request id -> array of received variables.
	pub Variables: Registry,

	/// Serializer handle -> `{ handle, viewType, options, ... }`.
	pub Serializers: Registry,

	/// Status-bar provider handle -> `{ handle, eventHandle, notebookType }`.
	pub CellStatusBarProviders: Registry,

	/// Cell-status-bar event handle -> change counter.
	pub CellStatusBarEvents: Registry,

	/// Kernel handle -> array of posted messages.
	pub KernelMessages: Registry,

	/// Renderer handle -> array of posted messages.
	pub RendererMessages: Registry,

	/// Monotonic notebook-editor id counter.
	pub NextEditorID: IDCounter,

	/// Monotonic untitled-notebook id counter.
	pub NextDocumentID: IDCounter,

	/// Controller id -> `{ controllerID, notebookType, label }`.
	pub Controllers: Registry,

	/// Renderer id -> renderer registration.
	pub Renderers: Registry,

	/// Monotonic renderer-messaging handle counter.
	pub NextMessagingID: IDCounter,

	/// Typed provider-registration broker: one owner per notebook provider
	/// key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

/// Notebook-state reactor tests (only compiled under `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod Reactor;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::CoreIDCounterRow as IDCounter;
