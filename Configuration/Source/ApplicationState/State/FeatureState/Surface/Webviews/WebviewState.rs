//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState: WebviewState
//!
//! ## Contract
//!
//! - With `ReactorSurfaceState`: the struct holds a single cheaply cloneable
//!   `Webviews: Reactor::Handle::Handle`. The typed `WebviewsReactor` solely
//!   owns the `ActiveWebviews`, `ViewProviders`, `Serializers` and `Runtime`
//!   tables once started and publishes immutable snapshots through
//!   `Reactor::Latest`. Reads borrow the latest snapshot with no mutex.
//! - With `ReactorSurfaceState`: the writers `AddOrUpdate`, `Remove`, `Clear`,
//!   `MarkReady`, `SetHTML`, `RegisterViewProvider`, `UnregisterViewProvider`,
//!   `RegisterSerializer`, `UnregisterSerializer`, `SetRuntime`,
//!   `RemoveRuntime`, `UpdateRuntime` and `MigrateRuntime` are `async fn`: each
//!   awaits the owning actor's reply after the new snapshot has been published.
//!   Without the feature, their default-mode signatures and bodies are
//!   unchanged.
//! - With `ReactorSurfaceState`: `UpdateRuntime` accepts
//!   `FnOnce(&mut WebviewRuntime) + Send + 'static` because the closure runs
//!   inside the actor.
//! - All readers (`GetAll`, `Get`, `Count`, `Contains`, `GetHTML`,
//!   `GetViewProvider`, `ViewProviderCount`, `GetSerializer`,
//!   `SerializerCount`, `GetRuntime`, `GetClusters`) keep their synchronous
//!   signatures in both modes.
//! - `SetTitle` and `SetVisible` exist only with `ReactorSurfaceState`; they
//!   replace the direct `ActiveWebviews.update` calls in `SetWebviewOptions`
//!   and `RevealWebviewPanel`.
//! - `Default` never spawns a task: a reactor-mode handle starts with an empty
//!   snapshot and lazily starts its actor on the first async write through a
//!   shared `tokio::sync::OnceCell`, so `WebviewState::default()` is valid
//!   outside a Tokio runtime.

/// Active webviews state containing webviews by ID.
#[derive(Clone)]
pub struct WebviewsWebviewState {
	/// Active webviews organized by ID.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub ActiveWebviews: Arc<BBTreeMap<String, WebviewStateDTO>>,

	/// Webview view providers keyed by view id.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub ViewProviders: Arc<BBTreeMap<String, WebviewProviderRegistration>>,

	/// Webview panel serializers keyed by view type.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub Serializers: Arc<BBTreeMap<String, WebviewProviderRegistration>>,

	/// Per-panel runtime state keyed by handle.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub Runtime: Arc<BBTreeMap<String, WebviewRuntime>>,

	/// `ReactorSurfaceState` mode: handle reading the reactor's latest
	/// immutable snapshot and sending it typed commands. The reactor solely
	/// owns the active webviews, view providers, serializers and runtime
	/// tables.
	#[cfg(feature = "ReactorSurfaceState")]
	pub Webviews: Reactor::Handle::Handle,

	/// Typed provider-registration broker: one owner per view provider or
	/// serializer key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

pub mod GetAll;

pub mod Get;

pub mod AddOrUpdate;

pub mod Remove;

pub mod Clear;

pub mod Count;

pub mod Contains;

pub mod MarkReady;

pub mod SetHTML;

pub mod GetHTML;

pub mod RegisterViewProvider;

pub mod UnregisterViewProvider;

pub mod GetViewProvider;

pub mod ViewProviderCount;

pub mod RegisterSerializer;

pub mod UnregisterSerializer;

pub mod GetSerializer;

pub mod SerializerCount;

pub mod GetRuntime;

pub mod SetRuntime;

pub mod RemoveRuntime;

pub mod UpdateRuntime;

pub mod GetClusters;

pub mod MigrateRuntime;

#[cfg(feature = "ReactorSurfaceState")]
pub mod SetTitle;

#[cfg(feature = "ReactorSurfaceState")]
pub mod SetVisible;

/// Typed webviews reactor (only compiled under `ReactorSurfaceState`).
#[cfg(feature = "ReactorSurfaceState")]
pub mod Reactor;

use std::sync::Arc;

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
			WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
		},
	},
	dev_log,
};
