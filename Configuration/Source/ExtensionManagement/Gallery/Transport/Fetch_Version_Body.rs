//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Fetch_Version_Body: Fetch_Version_Body

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::ExtensionManagement::Gallery::Transport::Client;

/// Fetches one explicit version's detail body, trying the generic version
/// endpoint and then the platform-qualified endpoint.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Publisher:&str,

	Name:&str,

	Version:&str,

	Preferred:&str,
) -> Option<Value> {
	let Client = Client::Fn().ok()?;

	let Generic = format!(
		"{}/{Publisher}/{Name}/{Version}",
		Common::Probe::Gallery::Service
	);

	let mut Response = Client.get(&Generic).send().await.ok()?;

	if !Response.status().is_success() && Preferred != "universal" {
		let PlatformURL = format!(
			"{}/{Publisher}/{Name}/{Preferred}/{Version}",
			Common::Probe::Gallery::Service
		);

		if let Ok(Retry) = Client.get(&PlatformURL).send().await {
			if Retry.status().is_success() {
				Response = Retry;
			}
		}
	}

	if !Response.status().is_success() {
		return None;
	}

	Response.json::<Value>().await.ok()
}
