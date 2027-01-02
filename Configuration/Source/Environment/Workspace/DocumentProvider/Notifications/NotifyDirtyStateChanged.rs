//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyDirtyStateChanged: notifies Cocoon that a document's dirty flag changed

/// Notifies Cocoon that a document's dirty flag changed.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,

	is_dirty: bool,
) {
	SendDocumentMetadata::Fn(
		Environment,
		"$acceptDirtyStateChanged",
		uri,
		json!(is_dirty),
	)
	.await;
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
use super::SendDocumentMetadata;
