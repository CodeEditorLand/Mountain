//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Request::Send: sends one reverse request to the sidecar that owns the provider

/// Sends one reverse request to the sidecar that owns the provider.
pub(crate) async fn Fn(
	Registration: &Registration,

	Method: &str,

	Payload: Value,

	TimeoutMilliseconds: u64,
) -> Result<Value, String> {
	Vine::Client::Dispatch::SendRequest::Fn(
		&Registration.SideCarIdentifier,
		Method.to_string(),
		Payload,
		TimeoutMilliseconds,
	)
	.await
	.map_err(|Error| Error.to_string())
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use super::super::super::Registry::{self, Registration};
