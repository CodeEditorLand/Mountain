//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterCreate
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:createExtensionHost`: allocates the next
//! extension-host id for VS Code's starter protocol. Mountain owns one host
//! process (Cocoon); the id is a monotonic handle the starter protocol uses
//! to refer to a created host, so a restart cycle never reuses an old id.
//!
//! ## What it refuses
//!
//! - Nothing at this level: allocates and answers an id; spawning happens in
//!   `InitializeCocoon`, not here.

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

static NEXT_HOST_ID:AtomicU64 = AtomicU64::new(1);

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	let ID = NEXT_HOST_ID.fetch_add(1, Ordering::Relaxed);

	Ok(json!({ "id": ID.to_string() }))
}
