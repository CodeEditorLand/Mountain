//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Snapshot: immutable webviews snapshot
//!
//! ## Contract
//!
//! - `ReactorSnapshotRowType`: immutable view of the four webview tables
//!   published by `WebviewsReactor` through `Reactor::Latest`.
//! - `ActiveWebviews`: ordered map from panel id to an `Arc`-shared
//!   `WebviewStateDTO`.
//! - `ViewProviders`: ordered map from view id to an `Arc`-shared
//!   `WebviewProviderRegistration`.
//! - `Serializers`: ordered map from view type to an `Arc`-shared
//!   `WebviewProviderRegistration`.
//! - `Runtime`: ordered map from panel handle to an `Arc`-shared
//!   `WebviewRuntime`.
//! - Keys stay in ascending id order, matching the default `BBTreeMap`
//!   iteration order used by `GetClusters` and snapshot scans.
//! - Values are `Arc`-shared so a new snapshot shares every unchanged entry
//!   with previous snapshots.

/// Immutable webviews snapshot holding all four tables.
#[derive(Clone, Default)]
pub struct ReactorSnapshotRowType {
	/// Active webviews organized by id.
	pub ActiveWebviews: BBTreeMap<String, Arc<WebviewStateDTO>>,

	/// Webview view providers keyed by view id.
	pub ViewProviders: BBTreeMap<String, Arc<WebviewProviderRegistration>>,

	/// Webview panel serializers keyed by view type.
	pub Serializers: BBTreeMap<String, Arc<WebviewProviderRegistration>>,

	/// Per-panel runtime state keyed by handle.
	pub Runtime: BBTreeMap<String, Arc<WebviewRuntime>>,
}

impl ReactorSnapshotRowType {
	/// Creates an empty snapshot with all four tables empty.
	pub fn new() -> Self { Self::default() }
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::{
	DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	State::FeatureState::Surface::Webviews::{
		WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
		WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
	},
};
