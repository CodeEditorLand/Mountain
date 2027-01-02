//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyReadonlyStateChanged: notifies Cocoon that a document's read-only flag changed

/// Notifies Cocoon that a document's read-only flag changed.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,

	is_readonly: bool,
) {
	SendDocumentMetadata::Fn(
		Environment,
		"$acceptReadonlyStateChanged",
		uri,
		json!(is_readonly),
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
