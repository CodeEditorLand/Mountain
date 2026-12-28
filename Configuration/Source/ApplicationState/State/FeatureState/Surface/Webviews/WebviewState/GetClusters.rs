//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetClusters: GetClusters

impl Struct {

	/// Groups active panels by explicit cluster name or by
	/// `ExtensionIdentifier::ViewType` when no cluster is assigned.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetClusters(&self) -> HashMap<String, Vec<String>> {
		let mut Clusters:HashMap<String, Vec<String>> = HashMap::new();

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
	pub fn GetClusters(&self) -> HashMap<String, Vec<String>> {
		self.Webviews.Read(|Tables| {
			let mut Clusters:HashMap<String, Vec<String>> = HashMap::new();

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::WebviewState::Struct,
	},
	dev_log,
};
