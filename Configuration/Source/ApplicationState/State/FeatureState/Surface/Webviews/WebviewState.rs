//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState: WebviewState

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::Struct as WebviewProviderRegistration;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime;

/// Active webviews state containing webviews by ID.
#[derive(Clone)]
pub struct Struct {
	/// Active webviews organized by ID.
	pub ActiveWebviews:Arc<BBTreeMap<String, WebviewStateDTO>>,

	/// Webview view providers keyed by view id.
	pub ViewProviders:Arc<BBTreeMap<String, WebviewProviderRegistration>>,

	/// Webview panel serializers keyed by view type.
	pub Serializers:Arc<BBTreeMap<String, WebviewProviderRegistration>>,

	/// Per-panel runtime state keyed by handle.
	pub Runtime:Arc<BBTreeMap<String, WebviewRuntime>>,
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
