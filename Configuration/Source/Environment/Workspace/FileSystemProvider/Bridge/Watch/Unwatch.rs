//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Watch::Unwatch: asks the extension host to stop watching `Session` for the provider handle

/// Asks the extension host to stop watching `Session` for the provider handle.
pub async fn Fn(
	Registration: &Registration,

	Session: u64,
) -> Result<(), String> {
	Send::Fn(
		Registration,
		"fs.unwatch",
		json!({
			"handle": Registration.Handle,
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
