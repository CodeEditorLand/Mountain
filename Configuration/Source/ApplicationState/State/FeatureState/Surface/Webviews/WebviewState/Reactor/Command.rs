//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Command: Command

/// Typed commands accepted by the webviews reactor.
pub enum Command {
	/// Inserts or replaces an active webview and publishes a new snapshot.
	AddOrUpdate {
		/// Panel id.
		id: String,

		/// Complete webview state to store.
		webview: WebviewStateDTO,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes an active webview when present.
	Remove {
		/// Panel id.
		id: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Drops every active webview, leaving provider, serializer and runtime
	/// tables untouched.
	Clear {
		/// Completes after the empty active table has been published.
		reply: oneshot::Sender<()>,
	},

	/// Marks an existing webview ready.
	MarkReady {
		/// Panel id.
		id: String,

		/// Reports whether the panel existed.
		reply: oneshot::Sender<bool>,
	},

	/// Stores an existing webview's last HTML content.
	SetHTML {
		/// Panel id.
		id: String,

		/// Last HTML content to store.
		html: String,

		/// Reports whether the panel existed.
		reply: oneshot::Sender<bool>,
	},

	/// Updates an existing webview's title.
	SetTitle {
		/// Panel id.
		id: String,

		/// New title value.
		title: String,

		/// Completes after the new snapshot has been published (or after the
		/// absent-id no-op).
		reply: oneshot::Sender<()>,
	},

	/// Sets an existing webview's visibility flag.
	SetVisible {
		/// Panel id.
		id: String,

		/// New visibility value.
		visible: bool,

		/// Completes after the new snapshot has been published (or after the
		/// absent-id no-op).
		reply: oneshot::Sender<()>,
	},

	/// Stores the view provider registered for a view id.
	RegisterViewProvider {
		/// View id.
		view_id: String,

		/// Registration to store.
		registration: WebviewProviderRegistration,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes and returns the view provider registered for a view id.
	UnregisterViewProvider {
		/// View id.
		view_id: String,

		/// Replies with the removed registration, or `None` when absent.
		reply: oneshot::Sender<Option<WebviewProviderRegistration>>,
	},

	/// Stores the panel serializer registered for a view type.
	RegisterSerializer {
		/// View type.
		view_type: String,

		/// Registration to store.
		registration: WebviewProviderRegistration,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes and returns the panel serializer registered for a view type.
	UnregisterSerializer {
		/// View type.
		view_type: String,

		/// Replies with the removed registration, or `None` when absent.
		reply: oneshot::Sender<Option<WebviewProviderRegistration>>,
	},

	/// Stores a per-panel runtime entry.
	SetRuntime {
		/// Panel handle.
		id: String,

		/// Runtime entry to store.
		runtime: WebviewRuntime,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes and returns a per-panel runtime entry.
	RemoveRuntime {
		/// Panel handle.
		id: String,

		/// Replies with the removed runtime entry, or `None` when absent.
		reply: oneshot::Sender<Option<WebviewRuntime>>,
	},

	/// Applies a caller-supplied mutation to an existing runtime entry.
	UpdateRuntime {
		/// Panel handle.
		id: String,

		/// Mutation applied inside the actor, mirroring `BBTreeMap::update`.
		update: Box<dyn FnOnce(&mut WebviewRuntime) + Send + 'static>,

		/// Reports whether the runtime entry existed; `false` is a no-op.
		reply: oneshot::Sender<bool>,
	},

	/// Moves one runtime entry from an old handle to a new handle, rewriting
	/// its `Handle` field.
	MigrateRuntime {
		/// Source handle.
		from_id: String,

		/// Destination handle.
		to_id: String,

		/// Reports whether a source entry existed.
		reply: oneshot::Sender<bool>,
	},
}

use tokio::sync::oneshot;

use crate::ApplicationState::{
	DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	State::FeatureState::Surface::Webviews::{
		WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
		WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
	},
};
