//! # LibraryMountain::Transport::RendererAdapter::Contract::RendererTransport: renderer link seam
//!
//! ## Contract
//!
//! - `ContractRendererTransport`: the renderer link: one dispatch handle and
//!   one event sink. `Application_Handle` returns the Tauri handle owning the
//!   managed runtime; `Emit(Channel, Payload)` is the one event sink.
//!
//! ## Limits
//!
//! - Two methods only: dispatch handle lookup and event emission.

/// The renderer link: one dispatch handle and one event sink.
pub trait ContractRendererTransport: Send + Sync {
	/// Tauri handle owning the managed `ApplicationRunTime`; `None` when the
	/// transport has no Tauri host.
	fn Application_Handle(&self) -> Option<AppHandle>;

	/// Emits one renderer event on `Channel`.
	///
	/// # Errors
	///
	/// Returns the transport error text when the event cannot be delivered.
	fn Emit(&self, Channel: &str, Payload: Value) -> Result<(), String>;
}

use serde_json::Value;
use tauri::AppHandle;
