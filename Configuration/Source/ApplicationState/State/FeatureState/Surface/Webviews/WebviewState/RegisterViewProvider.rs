//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::RegisterViewProvider: RegisterViewProvider

impl Struct {

	/// Stores the view provider registered for `ViewID`.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn RegisterViewProvider(
		&self,

		ViewID:String,

		Registration:WebviewProviderRegistration,
	) {
		if let Err(Refusal) = self
			.Registrations
			.Replace_Webview(&format!("view:{ViewID}"), &Registration.Sidecar)

		{
			dev_log!(
				"extensions",

				"[WebviewState] View provider registration refused: {}",

				Refusal.Message
			);

			return;
		}

		let _ = self.ViewProviders.insert(ViewID, Registration);

		dev_log!("extensions", "[WebviewState] View provider registered");
	}

	/// Stores the view provider registered for `ViewID` through the owning
	/// reactor.
	///
	/// Under `ReactorSurfaceState` this is an `async fn`; the default mode
	/// signature is the synchronous map insert.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn RegisterViewProvider(
		&self,

		ViewID:String,

		Registration:WebviewProviderRegistration,
	) {
		if let Err(Refusal) = self
			.Registrations
			.Replace_Webview(&format!("view:{ViewID}"), &Registration.Sidecar)

		{
			dev_log!(
				"extensions",

				"[WebviewState] View provider registration refused: {}",

				Refusal.Message
			);

			return;
		}

		self.Webviews.RegisterViewProvider(ViewID, Registration).await;

		dev_log!("extensions", "[WebviewState] View provider registered");
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
		State::FeatureState::Surface::Webviews::{
			WebviewProviderRegistration::Struct as WebviewProviderRegistration,
			WebviewState::Struct,
		},
	},
	dev_log,
};
