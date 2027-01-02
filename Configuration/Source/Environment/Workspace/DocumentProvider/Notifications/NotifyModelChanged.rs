//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyModelChanged: notifies Cocoon that a document's content has changed

/// Notifies Cocoon that a document's content has changed.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,

	new_version: i64,

	changes: serde_json::Value,

	is_dirty: bool,

	is_undoing: bool,

	is_redoing: bool,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelChanged for: {}", uri);

	let payload = json!([
		json!({ "$mid": 1, "external": uri.to_string() }),
		ModelChangedEventData::Fn(
			new_version,
			changes,
			is_dirty,
			is_undoing,
			is_redoing,
		)
	]);

	match {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$acceptModelChanged".to_string(),
		payload,
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelChanged \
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
use super::ModelChangedEventData;
