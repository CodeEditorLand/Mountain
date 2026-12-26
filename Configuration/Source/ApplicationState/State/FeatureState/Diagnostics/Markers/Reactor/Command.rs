//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Command: Command

use std::collections::HashMap;

use Common::{
	SourceControlManagement::DTO::{Group, Provider, Resource},
	StatusBar::DTO::Struct as StatusBarDTO,
};

use tokio::sync::oneshot;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;

/// Typed commands accepted by the markers reactor.
pub enum Command {

	/// Inserts or replaces a custom document.
	AddOrUpdateCustomDocument {
		/// Custom document ID.
		id:String,

		/// Custom document state to store.
		document:CustomDocumentStateDTO,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes a custom document by ID.
	RemoveCustomDocument {
		/// Custom document ID to remove.
		id:String,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Inserts or replaces a status bar item.
	AddOrUpdateStatusBarItem {
		/// Status bar item ID.
		id:String,

		/// Status bar item to store.
		item:StatusBarDTO,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes a status bar item by ID.
	RemoveStatusBarItem {
		/// Status bar item ID to remove.
		id:String,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Returns the current SCM provider handle counter and increments it.
	NextProviderHandle {
		/// The handle value before incrementing.
		reply:oneshot::Sender<u32>,
	},

	/// Records the active SCM provider handle.
	SetActiveProvider {
		/// Provider handle to record (0 clears the selection).
		handle:u32,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Inserts or replaces an SCM provider.
	InsertProvider {
		/// Provider handle key.
		handle:u64,

		/// Provider state to store.
		provider:Provider::Struct,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Replaces an existing SCM provider.
	UpdateProvider {
		/// Provider handle key.
		handle:u64,

		/// Updated provider state.
		provider:Provider::Struct,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes an SCM provider by handle.
	RemoveProvider {
		/// Provider handle key.
		handle:u64,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Replaces a provider's group map.
	InsertGroups {
		/// Provider handle key.
		handle:u64,

		/// Complete group map for the provider.
		groups:HashMap<String, Group::Struct>,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Removes a provider's group map.
	RemoveGroups {
		/// Provider handle key.
		handle:u64,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},

	/// Upserts one group under an existing provider and returns the stored
	/// group, or `None` when the provider handle is unknown.
	UpsertGroup {
		/// Provider handle key.
		handle:u64,

		/// Group identifier.
		group_id:String,

		/// Group label to store.
		label:String,

		/// The stored group, or `None` for an unknown provider.
		reply:oneshot::Sender<Option<Group::Struct>>,
	},

	/// Replaces one group's resource list under a provider, creating the
	/// provider and group maps when absent.
	SetGroupResources {
		/// Provider handle key.
		handle:u64,

		/// Group identifier.
		group_id:String,

		/// Replacement resources for the group.
		resources:Vec<Resource::Struct>,

		/// Completes after the new snapshot has been published.
		reply:oneshot::Sender<()>,
	},
}
