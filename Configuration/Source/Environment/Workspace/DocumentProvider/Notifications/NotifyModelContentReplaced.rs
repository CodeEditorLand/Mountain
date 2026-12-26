//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyModelContentReplaced: fn

/// Notifies Cocoon that a document's full content was replaced (revert).
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	new_version:i64,

	content:&str,

	is_dirty:bool,
) {

	dev_log!(
		"model",

		"[DocumentProvider] Notifying ModelContentReplaced for: {}",

		uri
	);

	let payload = json!([
		json!({ "$mid": 1, "external": uri.to_string() }),

		json!({
			"changes": [],
			"content": content,
			"isDirty": is_dirty,
			"versionId": new_version,
		})
	]);

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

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

				"error: [DocumentProvider] Failed to send \
				 $acceptModelChanged for {}: {}",
				uri,

				error
			);
		},

		Ok(_) => {},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};

use serde_json::{Value, json};

use url::Url;

use crate::dev_log;
