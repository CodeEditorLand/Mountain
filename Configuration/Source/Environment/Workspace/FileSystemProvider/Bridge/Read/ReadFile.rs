//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::ReadFile: fn

/// Reads the bytes of `Resource`.
pub async fn Fn(
	Registration:&Registration,

	Resource:Value,
) -> Result<Vec<u8>, String> {
	let Reply = Send::Fn(
		Registration,
		"fs.readFile",
		json!({
			"handle": Registration.Handle,
			"resource": Resource,
		}),
		ReadTimeoutMilliseconds::Const,
	)
	.await?;

	DecodeBytes::Fn(&Reply)
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};
use crate::Environment::Workspace::FileSystemProvider::Registry::{self, Registration};
use super::super::Values::DecodeBytes;
use super::ReadTimeoutMilliseconds;
use crate::Environment::Workspace::FileSystemProvider::Bridge::Send;
