//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::Stat: fn

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};
use crate::Environment::Workspace::FileSystemProvider::Registry::{self, Registration};
use super::ReadTimeoutMilliseconds;
use crate::Environment::Workspace::FileSystemProvider::Bridge::Send;

/// Returns metadata for `Resource`.
pub async fn Fn(
	Registration:&Registration,

	Resource:Value,
) -> Result<Value, String> {
	Send::Fn(
		Registration,
		"fs.stat",
		json!({
			"handle": Registration.Handle,
			"resource": Resource,
		}),
		ReadTimeoutMilliseconds::Const,
	)
	.await
}
