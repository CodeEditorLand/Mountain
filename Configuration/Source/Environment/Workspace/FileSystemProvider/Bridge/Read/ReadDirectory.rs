//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::ReadDirectory: fn

/// Lists the directory `Resource` as `(Name, FileTypeBits)` pairs.
pub async fn Fn(
	Registration:&Registration,

	Resource:Value,
) -> Result<Vec<(String, u8)>, String> {
	let Reply = Send::Fn(
		Registration,
		"fs.readdir",
		json!({
			"handle": Registration.Handle,
			"resource": Resource,
		}),
		ReadTimeoutMilliseconds::Const,
	)
	.await?;

	DirectoryEntries::Fn(&Reply)
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};
use crate::Environment::Workspace::FileSystemProvider::Registry::{self, Registration};
use super::super::Values::DirectoryEntries;
use super::ReadTimeoutMilliseconds;
use crate::Environment::Workspace::FileSystemProvider::Bridge::Send;
