//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Watch::Watch: asks the extension host to watch `Resource` under `Session` for the provider handle

/// Asks the extension host to watch `Resource` under `Session` for the
/// provider handle.
pub async fn Fn(
	Registration: &Registration,

	Resource: Value,

	Session: u64,

	Options: Value,
) -> Result<(), String> {
	Send::Fn(
		Registration,
		"fs.watch",
		json!({
			"handle": Registration.Handle,
			"options": Options,
			"resource": Resource,
			"session": Session,
		}),
		ReadTimeoutMilliseconds::Const,
	)
	.await
	.map(|_| ())
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use super::super::{
	super::Registry::{self, Registration},
	ReadTimeoutMilliseconds,
	Send,
};
