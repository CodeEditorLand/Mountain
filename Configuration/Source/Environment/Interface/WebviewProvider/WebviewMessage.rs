//! # LibraryMountain::Environment::Interface::WebviewProvider::WebviewMessage: webview message envelope
//!
//! ## Contract
//!
//! - `WebviewProviderWebviewMessageRow`: serializable message envelope with
//!   `MessageIdentifier`, `MessageType`, JSON `Payload` and optional `Source`.
//! - `MUST` serialize field names as written (derive, no rename).
//!
//! ## Limits
//!
//! - Declaration only: does not validate or dispatch messages.

/// Message envelope for host ↔ webview IPC.
///
/// Carries a unique identifier, a type tag for dispatch, the JSON
/// payload, and an optional source identifier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebviewProviderWebviewMessageRow {
	/// Unique identifier for this message.
	pub MessageIdentifier: String,

	/// Type tag for message routing and dispatch.
	pub MessageType: String,

	/// JSON payload content.
	pub Payload: Value,

	/// Optional source identifier (e.g. extension or webview ID).
	pub Source: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
