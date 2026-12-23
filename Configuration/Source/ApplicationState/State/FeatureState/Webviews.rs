//! # LibraryMountain::ApplicationState::State::FeatureState::Webviews: webview panel table
//!
//! ## Contract
//!
//! - `WebviewState`: holds `ActiveWebviews`, a `BBTreeMap<String,
//!   WebviewStateDTO>` keyed by view id behind `Arc`, plus the
//!   `ViewProviders` and `Serializers` registration tables keyed by view id
//!   and view type, and the `Runtime` table keyed by handle.
//! - `GetAll() -> HashMap<String, WebviewStateDTO>` and `Get(<ID>) ->
//!   Option<WebviewStateDTO>`: clones of the stored panels.
//! - `AddOrUpdate(<ID>, <Webview>) -> ()`, `Remove(<ID>) -> ()`, `Clear() ->
//!   ()`, `Count() -> usize` and `Contains(<ID>) -> bool`: mutate and report
//!   the table.
//! - `RegisterViewProvider(<ViewID>, <Registration>)`,
//!   `UnregisterViewProvider(<ViewID>) -> Option<WebviewProviderRegistration>`,
//!   `GetViewProvider(<ViewID>) -> Option<WebviewProviderRegistration>`,
//!   `ViewProviderCount() -> usize` and the matching `RegisterSerializer` /
//!   `UnregisterSerializer` / `GetSerializer` / `SerializerCount` methods
//!   store and remove webview view-provider and panel-serializer handles.
//! - `WebviewProviderRegistration`: the `Handle`, `Sidecar` and optional
//!   `Options` recorded for one registered view provider or serializer.
//! - `MarkReady(<ID>) -> bool` and `SetHTML(<ID>, <HTML>) -> bool`: apply the
//!   change to the entry under `<ID>` and report whether it was present.
//! - `GetHTML(<ID>) -> Option<String>`: the stored HTML for `<ID>`.
//! - `WebviewRuntime`: per-panel runtime state (`Paused`, `Offline`,
//!   `Cluster`, `CustomProtocols`, `Performance`, and an optional visibility
//!   monitor `AbortHandle`), stored in `Runtime` keyed by handle.
//! - `WebviewPerformance`: create/first-message/last-activity timestamps,
//!   posted/received message counts, HTML bytes, visibility changes, paused
//!   duration and pause-start timestamp.
//! - `GetRuntime`/`SetRuntime`/`RemoveRuntime`/`UpdateRuntime` read and mutate
//!   one runtime entry; `GetClusters` groups active panels by explicit cluster
//!   or by `ExtensionIdentifier::ViewType`; `MigrateRuntime` moves one entry
//!   from an old handle to a new handle.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored panel.
//! - Refuses an unknown `<ID>`: `Get` and `GetHTML` return `None`, `MarkReady`
//!   and `SetHTML` return `false` (mechanism: `Option`, `bool`);
//!   `UnregisterViewProvider` and `UnregisterSerializer` return the removed
//!   registration or `None` when it was absent.
//!
//! ## Limits
//!
//! - `MarkReady` and `SetHTML` do not create a missing entry;
//!   `BBTreeMap::update` yields no entry for an unknown id.
//! - `AddOrUpdate` ignores the `Result` from `BBTreeMap::insert`; `Remove` and
//!   `Clear` ignore the removed value.
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.
//! - View-provider and serializer registrations are process-local and are not
//!   persisted; a restart loses them until the extension host re-registers.
//! - Runtime entries are process-local and are not persisted; `GetClusters`
//!   includes active panels only and does not prune stale runtime entries.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{ApplicationState::DTO::WebviewStateDTO::WebviewStateDTO, dev_log};

/// One registered webview view provider or panel serializer.
#[derive(Clone, Debug)]
pub struct WebviewProviderRegistration {
	/// Provider handle minted by Mountain or supplied by the extension host.
	pub Handle:u32,

	/// Cocoon sidecar that hosts the provider.
	pub Sidecar:String,

	/// Optional view-provider options (unused for panel serializers).
	pub Options:Option<Value>,
}

/// Per-panel runtime state that is not part of the serialisable panel DTO.
#[derive(Clone, Default)]
pub struct WebviewRuntime {
	/// Panel handle this runtime entry belongs to.
	pub Handle:String,

	/// Whether the content script is paused because the panel is hidden.
	pub Paused:bool,

	/// Whether the panel is in provider-level offline mode.
	pub Offline:bool,

	/// Optional explicit cluster name; `None` groups by extension/view type.
	pub Cluster:Option<String>,

	/// Custom URL schemes allowed in this panel's navigation policy.
	pub CustomProtocols:Vec<String>,

	/// Performance and activity counters for this panel.
	pub Performance:WebviewPerformance,

	/// Abort handle of the visibility monitor task, when one is running.
	pub Monitor:Option<tokio::task::AbortHandle>,
}

/// Performance and activity counters for one webview panel.
#[derive(Clone, Debug, Default)]
pub struct WebviewPerformance {
	/// Creation time in unix milliseconds.
	pub CreatedAtMs:u64,

	/// First message received from the content script in unix milliseconds.
	pub FirstMessageAtMs:u64,

	/// Last activity (message, HTML or visibility change) in unix ms.
	pub LastActivityAtMs:u64,

	/// Messages received from the content script.
	pub MessagesReceived:u64,

	/// Messages posted to the content script.
	pub MessagesPosted:u64,

	/// Bytes of the last HTML set for the panel.
	pub HtmlBytes:u64,

	/// Number of visibility transitions observed.
	pub VisibilityChanges:u64,

	/// Total time spent paused, in milliseconds.
	pub PausedDurationMs:u64,

	/// Timestamp the current pause started, or 0 when not paused.
	pub PauseStartedAtMs:u64,
}

/// Active webviews state containing webviews by ID.
#[derive(Clone)]
pub struct WebviewState {
	/// Active webviews organized by ID.
	pub ActiveWebviews:Arc<BBTreeMap<String, WebviewStateDTO>>,

	/// Webview view providers keyed by view id.
	pub ViewProviders:Arc<BBTreeMap<String, WebviewProviderRegistration>>,

	/// Webview panel serializers keyed by view type.
	pub Serializers:Arc<BBTreeMap<String, WebviewProviderRegistration>>,

	/// Per-panel runtime state keyed by handle.
	pub Runtime:Arc<BBTreeMap<String, WebviewRuntime>>,
}

impl Default for WebviewState {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[WebviewState] Initializing default webview state..."
		);

		Self {
			ActiveWebviews:Arc::new(BBTreeMap::new()),

			Serializers:Arc::new(BBTreeMap::new()),

			ViewProviders:Arc::new(BBTreeMap::new()),

			Runtime:Arc::new(BBTreeMap::new()),
		}
	}
}

impl WebviewState {
	/// Gets all active webviews.
	pub fn GetAll(&self) -> HashMap<String, WebviewStateDTO> {
		self.ActiveWebviews.range_cloned::<String, _>(..).collect()
	}

	/// Gets a webview by its ID.
	pub fn Get(&self, id:&str) -> Option<WebviewStateDTO> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.clone())
	}

	/// Adds or updates a webview.
	pub fn AddOrUpdate(&self, id:String, webview:WebviewStateDTO) {
		let _ = self.ActiveWebviews.insert(id, webview);

		dev_log!("extensions", "[WebviewState] Webview added/updated");
	}

	/// Removes a webview by its ID.
	pub fn Remove(&self, id:&str) {
		self.ActiveWebviews.remove(id);

		dev_log!("extensions", "[WebviewState] Webview removed: {}", id);
	}

	/// Clears all active webviews.
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.ActiveWebviews.remove(&ID);
		}

		dev_log!("extensions", "[WebviewState] All webviews cleared");
	}

	/// Gets the count of active webviews.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if a webview exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveWebviews.contains_key(id)
	}

	/// Marks the webview `id` ready; answers whether the id was present.
	pub fn MarkReady(&self, id:&str) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.MarkReady();
			})
			.is_some()
	}

	/// Stores the webview `id`'s last HTML content; answers whether the id
	/// was present.
	pub fn SetHTML(&self, id:&str, HTML:String) -> bool {
		self.ActiveWebviews
			.update(id, |_, Webview| {
				Webview.UpdateHTML(HTML.clone());
			})
			.is_some()
	}

	/// The last HTML stored for the webview `id`, if any.
	pub fn GetHTML(&self, id:&str) -> Option<String> {
		self.ActiveWebviews.read(id, |_, Webview| Webview.HTML.clone())
	}

	/// Stores the view provider registered for `ViewID`.
	pub fn RegisterViewProvider(
		&self,

		ViewID:String,

		Registration:WebviewProviderRegistration,
	) {
		let _ = self.ViewProviders.insert(ViewID, Registration);

		dev_log!(
			"extensions",
			"[WebviewState] View provider registered"
		);
	}

	/// Removes and returns the view provider registered for `ViewID`.
	pub fn UnregisterViewProvider(
		&self,

		ViewID:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.ViewProviders.remove(ViewID);

		if Removed.is_some() {
			dev_log!(
				"extensions",
				"[WebviewState] View provider removed: {}",
				ViewID
			);
		}

		Removed
	}

	/// Returns the view provider registered for `ViewID`.
	pub fn GetViewProvider(
		&self,

		ViewID:&str,
	) -> Option<WebviewProviderRegistration> {
		self.ViewProviders
			.read(ViewID, |_, Registration| Registration.clone())
	}

	/// Returns how many view providers are registered.
	pub fn ViewProviderCount(&self) -> usize {
		self.ViewProviders
			.range_cloned::<String, _>(..)
			.count()
	}

	/// Stores the panel serializer registered for `ViewType`.
	pub fn RegisterSerializer(
		&self,

		ViewType:String,

		Registration:WebviewProviderRegistration,
	) {
		let _ = self.Serializers.insert(ViewType, Registration);

		dev_log!(
			"extensions",
			"[WebviewState] Panel serializer registered"
		);
	}

	/// Removes and returns the panel serializer registered for `ViewType`.
	pub fn UnregisterSerializer(
		&self,

		ViewType:&str,
	) -> Option<WebviewProviderRegistration> {
		let Removed = self.Serializers.remove(ViewType);

		if Removed.is_some() {
			dev_log!(
				"extensions",
				"[WebviewState] Panel serializer removed: {}",
				ViewType
			);
		}

		Removed
	}

	/// Returns the panel serializer registered for `ViewType`.
	pub fn GetSerializer(
		&self,

		ViewType:&str,
	) -> Option<WebviewProviderRegistration> {
		self.Serializers
			.read(ViewType, |_, Registration| Registration.clone())
	}

	/// Returns how many panel serializers are registered.
	pub fn SerializerCount(&self) -> usize {
		self.Serializers
			.range_cloned::<String, _>(..)
			.count()
	}

	/// Returns the runtime entry for `ID`.
	pub fn GetRuntime(&self, ID:&str) -> Option<WebviewRuntime> {
		self.Runtime.read(ID, |_, Runtime| Runtime.clone())
	}

	/// Stores the runtime entry for `ID`.
	pub fn SetRuntime(&self, ID:String, Runtime:WebviewRuntime) {
		let _ = self.Runtime.insert(ID, Runtime);
	}

	/// Removes the runtime entry for `ID` and returns it.
	pub fn RemoveRuntime(&self, ID:&str) -> Option<WebviewRuntime> {
		self.Runtime.remove(ID)
	}

	/// Applies `Update` to the runtime entry for `ID`; answers whether the
	/// entry existed.
	pub fn UpdateRuntime(
		&self,

		ID:&str,

		Update:impl FnOnce(&mut WebviewRuntime),
	) -> bool {
		self.Runtime
			.update(ID, |_, Runtime| Update(Runtime))
			.is_some()
	}

	/// Groups active panels by explicit cluster name or by
	/// `ExtensionIdentifier::ViewType` when no cluster is assigned.
	pub fn GetClusters(&self) -> HashMap<String, Vec<String>> {
		let mut Clusters:HashMap<String, Vec<String>> = HashMap::new();

		let _ = self.ActiveWebviews.scan::<String, ()>(.., |Handle, Webview| {
			let Cluster = self
				.Runtime
				.read(Handle.as_str(), |_, Runtime| Runtime.Cluster.clone())
				.flatten()
				.unwrap_or_else(|| {
					format!(
						"{}::{}",
						Webview.ExtensionIdentifier, Webview.ViewType
					)
				});

			Clusters.entry(Cluster).or_default().push(Handle.clone());

			std::ops::ControlFlow::Continue(())
		});

		Clusters
	}

	/// Moves the runtime entry for `FromID` to `ToID`; answers whether a
	/// source entry existed.
	pub fn MigrateRuntime(&self, FromID:&str, ToID:&str) -> bool {
		match self.RemoveRuntime(FromID) {
			Some(mut Runtime) => {
				Runtime.Handle = ToID.to_string();

				self.SetRuntime(ToID.to_string(), Runtime);

				true
			},

			None => false,
		}
	}
}
