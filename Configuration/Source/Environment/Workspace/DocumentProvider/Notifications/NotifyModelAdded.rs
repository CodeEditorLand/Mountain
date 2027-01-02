//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyModelAdded: notifies Cocoon that a new document model has been added

/// Notifies Cocoon that a new document model has been added.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_state_dto: &serde_json::Value,
) {
	let uri_string =
		M!(document_state_dto |> Key("URI") |> Texted |> Or("unknown"));

	dev_log!(
		"model",
		"[DocumentProvider] Notifying ModelAdded for: {}",
		uri_string
	);

	let payload = json!([document_state_dto]);

	match {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$acceptModelAdded".to_string(),
		payload,
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelAdded \
				 for {}: {}",
				uri_string,
				error
			);
		},

		Ok(_) => {},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};
use serde_json::{Value, json};
use url::Url;

use crate::dev_log;
