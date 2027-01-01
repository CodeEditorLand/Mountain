//! # LibraryMountain::Command::Relay::SkyCommandRelay::New: relay constructor
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Struct`: builds the relay over the composition's
//!   application handle.
//! - `ExecuteAwait` additionally reads the managed `Arc<ApplicationState>` from
//!   that handle to reach the shared pending-UI-request map.
//!
//! ## Limits
//!
//! - Does not resolve or cache the main webview at construction time.

impl RelaySkyCommandRelay {

	/// Builds a relay over the composition's application handle.
	///
	/// `ExecuteAwait` additionally reads the managed `Arc<ApplicationState>`
	/// from that handle to reach the shared pending-UI-request map.
	pub fn New(ApplicationHandle:AppHandle<Wry>) -> Self {
		Self { ApplicationHandle }
	}
}

use tauri::{AppHandle, Wry};

use super::RelaySkyCommandRelay;
