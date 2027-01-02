//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyModelRemoved: notifies Cocoon that a document has been closed or renamed

/// Notifies Cocoon that a document has been closed or renamed.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelRemoved for: {}", uri);

	let payload = json!([json!({ "$mid": 1, "external": uri.to_string() })]);

	match {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$acceptModelRemoved".to_string(),
		payload,
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelRemoved \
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
