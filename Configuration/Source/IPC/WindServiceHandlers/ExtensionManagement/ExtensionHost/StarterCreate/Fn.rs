//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterCreate::Fn::Fn: `extensionHostStarter:createExtensionHost` handler
//!

/// Allocates and returns the next extension-host id.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	Ok(
		json!({ "id": NEXT_HOST_ID.fetch_add(1, Ordering::Relaxed).to_string() }),
	)
}

use std::sync::atomic::Ordering;

use serde_json::{Value, json};

use super::NextHostID::Const as NEXT_HOST_ID;
