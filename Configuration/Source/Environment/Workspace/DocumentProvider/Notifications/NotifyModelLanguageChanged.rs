//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyModelLanguageChanged: fn

/// Notifies Cocoon that a document's language identifier changed.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	language_id:&str,
) {

	SendDocumentMetadata::Fn(
		Environment,

		"$acceptModelLanguageChanged",

		uri,

		json!(language_id),
	)
	.await;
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

use super::SendDocumentMetadata;
