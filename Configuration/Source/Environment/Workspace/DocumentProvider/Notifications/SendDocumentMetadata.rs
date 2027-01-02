//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::SendDocumentMetadata: sends one document-metadata notification with the tagged URI components

/// Sends one document-metadata notification with the tagged URI components.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	method: &str,

	uri: &Url,

	value: Value,
) {
	dev_log!("model", "[DocumentProvider] Notifying {} for: {}", method, uri);

	let payload =
		json!([json!({ "$mid": 1, "external": uri.to_string() }), value]);

	match {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		method.to_string(),
		payload,
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send {} for {}: {}",
				method,
				uri,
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
