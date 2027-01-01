//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetClusters: GetClusters

impl WebviewsWebviewState {

	/// Groups active panels by explicit cluster name or by
	/// `ExtensionIdentifier::ViewType` when no cluster is assigned.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetClusters(&self) -> BBTreeMap<String, Vec<String>> {
		let mut Clusters:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

		let _ =
			self.ActiveWebviews.scan::<String, ()>(.., |Handle, Webview| {
				Clusters
					.entry(
						self.Runtime
							.read(Handle.as_str(), |_, Runtime| {
								Runtime.Cluster.clone()
							})
							.flatten()
							.unwrap_or_else(|| {
								format!(
									"{}::{}",

									Webview.ExtensionIdentifier,

									Webview.ViewType
								)
							}),
					)
					.or_default()
					.push(Handle.clone());

				std::ops::ControlFlow::Continue(())
			});

		Clusters
	}

	/// Groups active panels by explicit cluster name or by
	/// `ExtensionIdentifier::ViewType` when no cluster is assigned, from the
	/// latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetClusters(&self) -> BBTreeMap<String, Vec<String>> {
		self.Webviews.Read(|Tables| {
			let mut Clusters:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

			for (Handle, Webview) in &Tables.ActiveWebviews {
				Clusters
					.entry(
						Tables
							.Runtime
							.get(Handle.as_str())
							.and_then(|Runtime| Runtime.Cluster.clone())
							.unwrap_or_else(|| {
								format!(
									"{}::{}",

									Webview.ExtensionIdentifier,

									Webview.ViewType
								)
							}),
					)
					.or_default()
					.push(Handle.clone());
			}

			Clusters
		})
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::WebviewsWebviewState,
	},
	dev_log,
};
