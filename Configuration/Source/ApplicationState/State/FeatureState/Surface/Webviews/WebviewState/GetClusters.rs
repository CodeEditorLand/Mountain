//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::GetClusters: GetClusters

impl Struct {
	/// Groups active panels by explicit cluster name or by
	/// `ExtensionIdentifier::ViewType` when no cluster is assigned.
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
