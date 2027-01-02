//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::NotifyEncodingChanged: notifies Cocoon that a document's encoding changed

/// Notifies Cocoon that a document's encoding changed.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: &Url,

	encoding: &str,
) {
	SendDocumentMetadata::Fn(
		Environment,
		"$acceptEncodingChanged",
		uri,
		json!(encoding),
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
