//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyModelSaved: notifies Cocoon that a document has been saved to disk

/// Notifies Cocoon that a document has been saved to disk.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelSaved for: {}", uri);

	let payload = json!([json!({ "$mid": 1, "external": uri.to_string() })]);

	match {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$acceptModelSaved".to_string(),
		payload,
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelSaved \
				 for {}: {}",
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
